package main;
use strict;
use warnings;
use Test2::V0;
use Carp                         qw(croak);
use Cwd                          qw(abs_path);
use File::Find                   ();
use File::Spec                   ();
use File::Temp                   qw(tempfile);
use FindBin                      ();
use Pod::Checker                 ();
use Math::RiceMath::FluidNetwork ();

my $dist = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );
my $lib  = abs_path( File::Spec->catdir( $dist, 'lib' ) );

sub read_text {
    my ($path) = @_;
    open my $handle, '<', $path or croak "open $path: $!";
    local $/ = undef;
    my $text = <$handle>;
    close $handle or croak "close $path: $!";
    return $text;
}

# Given all modules, when POD is checked, then errors and warnings are zero.
my @modules;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub { push @modules, $File::Find::name if /[.]pm\z/msx && -f $_; },
    },
    $lib
);
ok( scalar @modules, 'module files found' );
for my $path ( sort @modules ) {
    my $checker = Pod::Checker->new( -warnings => 2 );
    $checker->parse_from_file($path);
    is( $checker->num_errors,   0, "$path has no POD errors" );
    is( $checker->num_warnings, 0, "$path has no POD warnings" );
}

# Given the main POD, when headings are read, then CPAN sections occur in order.
my $module = File::Spec->catfile( $lib, 'Math', 'RiceMath', 'FluidNetwork.pm' );
my $source = read_text($module);
my ($pod)  = $source =~ m{^__END__\s*\n(.*)\z}msx;
$pod //= q{};
my @required = (
    'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
    'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
    'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
    'COPYRIGHT AND LICENSE'
);
my @headings = $pod =~ m{^=head1[ ]+([^\n]+)}gmsx;
is( \@headings, \@required, 'all 13 CPAN sections in order' );
like( $pod, qr{https://justanyone[.]com}msx, 'copyright site is present' );

# Given exports, when their POD is read, then each has a non-empty head2 section.
my %entries = $pod =~ m{^=head2[ ]+(\w+)\s*\n(.*?)(?=^=head[12]|^=cut|\z)}gmsx;
for my $name (@Math::RiceMath::FluidNetwork::EXPORT_OK) {
    ok( exists $entries{$name} && $entries{$name} =~ m{\S}msx, "$name has documentation" );
    for my $note (qw(Call Inputs Returns Errors Example)) {
        like( $entries{$name} // q{}, qr{B<\Q$note\E:>}msx, "$name documents $note" );
    }
}

# Given Changes, when the release is read, then it includes the current version.
my $changes = File::Spec->catfile( $dist, 'Changes' );
ok( -f $changes, 'Changes exists' );
my $version = $Math::RiceMath::FluidNetwork::VERSION;
$version =~ s{\Av}{}msx;
like( read_text($changes), qr{\bv?\Q$version\E\b}msx, 'Changes names this version' );

# Given the SYNOPSIS, when run as a program, then it prints calculated results.
my ($synopsis) = $pod =~ m{^=head1[ ]SYNOPSIS\s*\n(.*?)(?=^=head1|\z)}msx;
$synopsis //= q{};
my $program = join q{}, $synopsis =~ m{^([ \t]+[^\n]*\n)}gmsx;
$program =~ s{^[ ]{4}}{}gmsx;
like( $program, qr{use[ ]strict;}msx,                           'SYNOPSIS enables strict' );
like( $program, qr{use[ ]warnings;}msx,                         'SYNOPSIS enables warnings' );
like( $program, qr{use[ ]Math::RiceMath::FluidNetwork[ ]qw}msx, 'SYNOPSIS imports functions' );
unlike( $program, qr{\$VERSION}msx, 'SYNOPSIS calculates results instead of printing VERSION' );
my $native          = eval { Math::RiceMath::FluidNetwork::library_path() };
my $discovery_error = $@;
my $explicit        = $ENV{RICEMATH_FLUIDNETWORK_LIB} || $ENV{RICEMATH_FLUID_NETWORK_LIB};
SKIP: {
    skip 'native library is not installed; set RICEMATH_FLUIDNETWORK_LIB',
        4 + scalar @Math::RiceMath::FluidNetwork::EXPORT_OK
        if !$native
        && !$explicit
        && ref $discovery_error
        && $discovery_error->isa('Math::RiceMath::FluidNetwork::Error::LibraryNotFound');
    my ($setup)  = $pod =~ m{^=head1[ ]FUNCTIONS\s*\n(.*?)(?=^=head2)}msx;
    my $shared   = join q{}, ( $setup // q{} ) =~ m{^([ \t]+[^\n]*\n)}gmsx;
    my $examples = "use strict; use warnings;\nuse Math::RiceMath::FluidNetwork qw("
        . join( q{ }, @Math::RiceMath::FluidNetwork::EXPORT_OK ) . ");\n";
    for my $name (@Math::RiceMath::FluidNetwork::EXPORT_OK) {
        my ($example) = $entries{$name} =~ m{B<Example:>[ ]C<<[ ](.*?)[ ]>>}msx;
        ok( defined $example, "$name has a code example" );
        $examples .= "{\n$shared\n" . ( $example // q{} ) . "\n}\n";
    }
    $examples .= "print qq{All function examples passed\\n};\n";
    for my $case ( [ SYNOPSIS => $program ], [ FUNCTIONS => $examples ] ) {
        my ( $label,  $code )        = @{$case};
        my ( $script, $script_path ) = tempfile( SUFFIX => '.pl', UNLINK => 1 );
        print {$script} $code or croak "write $label: $!";
        close $script         or croak "close $label: $!";
        open my $child, '-|', $^X, "-I$lib", $script_path or croak "run $label: $!";
        local $/ = undef;
        my $output = <$child>;
        my $closed = close $child;
        ok( $closed, "$label exits successfully" );
        like( $output // q{}, qr{\S}msx, "$label prints results" );
    }
}
done_testing;
1;
