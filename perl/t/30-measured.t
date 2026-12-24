package main;
use strict;
use warnings;
use Test2::V0;
use Carp                         qw(croak);
use FindBin                      ();
use Math::RiceMath::FluidNetwork ();

my $reference = "$FindBin::Bin/../../tests/data/uncertain_reference.tsv";
plan skip_all => 'repository checkout required' if !-f $reference;
my $pm  = 'Math::RiceMath::FluidNetwork';
my $api = sub { my ($name) = @_; return $pm->can($name) };

sub bits { my ($x) = @_; return unpack 'H*', pack 'd>', $x; }

sub close_to {
    my ( $got, $want, $tol, $label ) = @_;
    my $scale = abs($want) > 1e-300 ? abs($want) : 1e-300;
    return ok( abs( $got - $want ) <= $tol * $scale, $label ) || diag("$got vs $want");
}

sub rows {
    open my $fh, '<', $reference or croak "open: $!";
    my @lines = <$fh>;
    close $fh or croak "close: $!";
    chomp @lines;
    return map { [ split /\t/msx, $_ ] } grep { length && !/\A\#/msx } @lines;
}

# Scenario: Perl plain compatibility.
# Given plain inputs, when the public API runs, then the types and errors are the plain ones.
{
    my $r = $api->('reynolds')->( 0.1, 0.2, 1e-6 );
    ok( !ref $r, 'scalar function returns a number' );
    is( ref $api->('emitter_flow')->( 0.5, 0.5, 20 ), 'ARRAY', 'pair function returns an array' );
    like(
        dies { $api->('reynolds')->( 0.1, 0.2 ) },
        qr/Wrong[ ]argument[ ]count/msx,
        'argument count error'
    );
    my $e = dies { $api->('reynolds')->( 0.1, -1, 1e-6 ) };
    isa_ok( $e, 'Math::RiceMath::FluidNetwork::Error::InvalidInput' );
    is( $e->field, 'diameter', 'plain error names the input' );
}

# Scenario: Perl reference results.
# Given the reference table, when mixed measured and plain inputs run, then nominal bits and gradients agree.
my $checked = 0;
for my $row ( rows() ) {
    my ( $name, $out, $xs, $ds ) = @{$row};
    my $f    = $api->($name) or next;
    my @x    = split /,/msx, $xs;
    my @d    = split /,/msx, $ds;
    my @u    = map { $_ % 2 == 0 ? 0.01 * abs $x[$_]                      : 0 } 0 .. $#x;
    my @args = map { $_ % 2 == 0 ? { value => $x[$_], std_dev => $u[$_] } : $x[$_] } 0 .. $#x;
    my $want = $f->(@x);
    my $got  = $f->(@args);
    ( $got, $want ) = ( $got->[$out], $want->[$out] ) if ref $want;
    is( bits( $got->{value} ), bits($want), "$name nominal bits" );
    my $variance = 0;

    for my $i ( 0 .. $#x ) {
        close_to( $got->{gradient}[$i], $d[$i], 1e-9, "$name gradient $i" );
        $variance += ( $got->{gradient}[$i] * $u[$i] )**2;
    }
    close_to( $got->{std_dev}, sqrt $variance, 1e-12, "$name std_dev" );
    $checked++;
}
ok( $checked >= 40, "reference rows checked: $checked" );
{
    my $exact = $api->('reynolds')->( { value => 0.1, std_dev => 0 }, 0.2, 1e-6 );
    is( $exact->{std_dev}, 0, 'all-exact deviation is zero' );
    is( bits( $exact->{value} ),
        bits( $api->('reynolds')->( 0.1, 0.2, 1e-6 ) ),
        'exact nominal bits'
    );
    my $single = $api->('reynolds_f32')->( 1, { value => 2, std_dev => 0.1 }, 3 );
    ok( $single->{std_dev} > 0, 'f32 form accepts a measured input' );
}

# Scenario: Perl variance propagation.
# Given independent deviations, when propagated, then the variance is the gradient sum and the correlated example matches.
{
    my $r = $api->('reynolds')->(
        { value => 0.1,  std_dev => 0.002 },
        { value => 0.2,  std_dev => 0.001 },
        { value => 1e-6, std_dev => 1e-8 }
    );
    my @u = ( 0.002, 0.001, 1e-8 );
    my @c = ( [ 1, 0.5, 0 ], [ 0.5, 1, 0 ], [ 0, 0, 1 ] );
    my ( $independent, $correlated ) = ( 0, 0 );
    for my $i ( 0 .. 2 ) {
        $independent += ( $r->{gradient}[$i] * $u[$i] )**2;
        $correlated  += $r->{gradient}[$i] * $r->{gradient}[$_] * $u[$i] * $u[$_] * $c[$i][$_]
            for 0 .. 2;
    }
    close_to( $r->{std_dev}**2, $independent, 1e-12, 'independent variance' );
    ok( $correlated != $independent && $correlated > 0,
        'correlated variance differs and is positive'
    );
}

# Scenario: Perl input errors.
# Given bad measured inputs, when the function runs, then the error names std_dev, the input or the correlation loss.
{
    my $inf = 9**9**9;
    for my $bad ( -1, $inf, -$inf, $inf - $inf ) {
        my $e = dies { $api->('reynolds')->( { value => 1, std_dev => $bad }, 1, 1 ) };
        is( $e->field, 'std_dev', "std_dev $bad rejected" );
    }
    my $e = dies { $api->('reynolds')->( { value => 1 }, 1, 1 ) };
    is( $e->field, 'std_dev', 'missing std_dev rejected' );
    my $object = bless { value => 1 }, 'RiceMath::Uncertain';
    $e = dies { $api->('reynolds')->( $object, 1, 1 ) };
    like( $e->reason, qr/correlation[ ]loss/msx, 'correlation loss' );
    $e = dies { $api->('reynolds')->( { value => 1, std_dev => 0.1 }, -1, 1 ) };
    is( $e->field, 'diameter', 'invalid nominal point keeps the core error' );
}

# Scenario: Perl limit warnings.
# Given an interval that leaves the range, when the function runs, then carp emits near_limit with the input.
{
    my @warnings;
    local $SIG{__WARN__} = sub { push @warnings, $_[0] };
    my ($r) = $api->('emitter_flow')->( 0.1, 0.5, { value => 0.1, std_dev => 1 } );
    ok( defined $r->[0],                                  'result returned' );
    ok( ( grep {/near_limit:[ ]pressure/msx} @warnings ), 'near_limit names the input' );
}

# Scenario: Perl corners and jumps.
# Given a seam inside the interval, when a step is larger than the limit, then only the affected output is undef with a reason.
{
    local $SIG{__WARN__} = sub { };
    my ( $r, $why ) = $api->('emitter_flow')->( 0.1, 0.5, { value => 0.1, std_dev => 1 } );
    ok( defined $r->[0] && !defined $r->[1], 'only the slope is unavailable' );
    like( $why->{1}, qr/unavailable[ ][(]pressure[)]/msx, 'unavailable reason names the input' );
}

# Scenario: Perl usage page.
# Given docs/perl.md, when the measured section is read, then the plain call comes first and the later text states the rules.
{
    open my $fh, '<', "$FindBin::Bin/../../docs/perl.md" or croak "perl.md: $!";
    local $/ = undef;
    my $page = <$fh>;
    close $fh or croak "perl.md: $!";
    my ($section) = $page =~ m{^\#\#[ ]Measured[ ]inputs\n(.*?)^\#\#[ ]Functions}msx;
    ok( defined $section, 'measured inputs section exists' );
    like( $section, qr{\A\s*Start[ ]with[ ]the[ ]plain[ ]call}msx, 'plain call first' );
    my $first = index $section, 'reynolds( 0.1, 0.2, 1e-6 )';
    ok( $first >= 0 && $first < index( $section, 'std_dev' ),
        'no uncertainty terms before the plain call'
    );
    like( $section, qr/plain[ ]call[ ]does[ ]not[ ]change/msx, 'plain calls unchanged' );
    like( $section, qr/independent[ ]of[ ]each[ ]other/msx,    'independence stated' );
    like(
        $section,
        qr/correlated[ ]%[.]6f.*?gradient|gradient.*?correlated/msx,
        'correlated example uses the gradient'
    );
}
done_testing;
1;
