package main;
use strict;
use warnings;
use Test2::V0;
use Carp                         qw(croak);
use FindBin                      ();
use Math::RiceMath::FluidNetwork ();

my $header = "$FindBin::Bin/../../capi/include/ricemath_fluidnetwork.h";
plan skip_all => 'repository checkout required' if !-f $header;

# Each exception has a reason. Names here are C names without the prefix.
my %exception = (
    error_kind     => 'error helper of the C library; the Error classes carry the kind',
    inp_convert_si => 'works in place on C table records; Perl passes tables only through inp_read',
    eps_run_curve_euler =>
        'needs a model with nested tables and tank curves; Perl has no curve table writer',
    eps_run_curve_trap =>
        'needs a model with nested tables and tank curves; Perl has no curve table writer',
    inp_write      =>
        'writes from C table records into a caller buffer; Perl has no table record writer',
);

sub header_names {
    my ($path) = @_;
    open my $in, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$in>;
    close $in or croak "$path: $!";
    my %seen;
    return grep { !$seen{$_}++ && !/_f32\z/msx } $text =~ m{int32_t[ ]rm_fluidnetwork_(\w+)\(}gmsx;
}

# Returns the names that are neither exported nor excepted.
sub missing {
    my ( $names, $have ) = @_;
    my %have = map { $_ => 1 } @{$have};
    return grep { !$have{$_} && !$exception{$_} } @{$names};
}

my @names = header_names($header);
ok( @names > 50, 'the header lists the functions' );

# Given the header, when the exports are compared, then each C function is in Perl or has a reason.
my @have = @Math::RiceMath::FluidNetwork::EXPORT_OK;
is( [ missing( \@names, \@have ) ], [], 'every C function is in Perl or excepted' );
for my $name ( grep { $exception{$_} } keys %exception ) {
    ok( length $exception{$name} > 20, "$name has a reason" );
}

# Given a copy of the exports without one function, when the check runs, then it names that function.
my @without = grep { $_ ne 'node_mix' && $_ ne 'node_mix_f32' } @have;
is( [ missing( \@names, \@without ) ], ['node_mix'], 'a missing function is named' );

# Given the header, when the f32 names are read, then each has an export.
my %have   = map  { $_ => 1 } @have;
my @single = grep { !$exception{$_} } @names;
is( [ grep { !$have{"${_}_f32"} } @single ], [], 'each function has an f32 form' );
done_testing;
1;
