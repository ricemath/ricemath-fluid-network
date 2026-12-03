package main;
use strict;
use warnings;
use Test2::V0;
use FindBin                      ();
use Carp                         qw(croak);
use Math::RiceMath::FluidNetwork ();
#<<<
# Given the C library, when each function of this row runs for two valid inputs, then the bits agree with
# the Rust core. The expected bits (double, then float) come from one run of the Rust core functions
# through the C library built by the gate; they are not computed here.
my $tank  = { elevation => 10, init_level => 2, min_level => 0.5, max_level => 5, diameter => 6 };
my $tank2 = { elevation => 0, init_level => 1, min_level => 0, max_level => 3, diameter => 4 };
my $pipe  = { start => 0, end => 1, length => 100, diameter => 0.3, roughness => 130, minor_loss => 0, open => 1 };
my $curve = [ [ 0, 0 ], [ 1, 10 ], [ 2, 25 ], [ 3, 45 ] ];
my $net   = { junctions => [ { elevation => 0, demand => 0.001 } ], reservoirs => [ { head => 30 } ], tanks => [],
    pipes => [ { start => 1, end => 0, length => 100, diameter => 0.3, roughness => 130, minor_loss => 0, open => 1 } ] };
my $net2  = { junctions => [ { elevation => 0, demand => 0 } ], reservoirs => [ { head => 30 } ],
    tanks => [$tank], pipes => [ { %{ $net->{pipes}[0] } }, { %{ $net->{pipes}[0] }, start => 0, end => 2 } ] };
sub fn { my ( $name, $s ) = @_; return Math::RiceMath::FluidNetwork->can( $name . $s ) // croak "no $name"; }
sub pump { my ($s) = @_; return fn( 'pump_curve_one_point', $s )->( 0.02, 30 ); }
sub eps {
    my ( $s, $model, $sizes ) = @_; my ( $work, $heads, $flows, $levels ) = @{$sizes};
    my @r = ( [ (0) x $work ], [ (0) x $heads ], [ (0) x $flows ], [ (0) x $levels ] );
    fn( 'eps_run', $s )->( { %{$model}, law => { kind => 0, viscosity => 1e-6 }, pattern => [ 1, 1.5 ], pattern_step => 3600,
        hydraulic_step => 3600, steps => 2 }, { tolerance => $s ? 0.001 : 1e-8, max_iterations => 100 }, { work => $r[0] },
        { heads => $r[1], flows => $r[2], levels => $r[3] } );
    return [ @{ $r[1] }, @{ $r[2] }, @{ $r[3] } ];
}
my $law = { kind => 0, viscosity => 1e-6 };
my @cases = (
    [ manning_loss => sub { $_[0]->( 0.05, 100, 0.3, 0.013 ) } ], [ manning_loss => sub { $_[0]->( 0.02, 50, 0.2, 0.012 ) } ],
    [ minor_loss => sub { $_[0]->( 0.05, 0.3, 2.5 ) } ], [ minor_loss => sub { $_[0]->( 0.1, 0.25, 1.2 ) } ],
    [ pipe_loss => sub { $_[0]->( $law, $pipe, 0.05 ) } ],
    [ pipe_loss => sub { $_[0]->( { kind => 2, viscosity => 1e-6 }, { %{$pipe}, roughness => 0.013 }, 0.02 ) } ],
    [ pump_curve_one_point => sub { $_[0]->( 0.02, 30 ) } ], [ pump_curve_one_point => sub { $_[0]->( 0.05, 45 ) } ],
    [ pump_curve_three_points => sub { $_[0]->( [ [ 0, 40 ], [ 0.03, 35 ], [ 0.06, 25 ] ] ) } ],
    [ pump_curve_three_points => sub { $_[0]->( [ [ 0, 60 ], [ 0.05, 50 ], [ 0.1, 30 ] ] ) } ],
    [ pump_gain => sub { $_[0]->( pump( $_[1] ), 1, 0.01 ) } ], [ pump_gain => sub { $_[0]->( pump( $_[1] ), 0.9, 0.02 ) } ],
    [ pump_flow_at_head => sub { $_[0]->( pump( $_[1] ), 1, 20 ) } ], [ pump_flow_at_head => sub { $_[0]->( pump( $_[1] ), 0.9, 25 ) } ],
    [ tank_area => sub { $_[0]->($tank) } ], [ tank_area => sub { $_[0]->($tank2) } ],
    [ tank_volume => sub { $_[0]->( $tank, 2 ) } ], [ tank_volume => sub { $_[0]->( $tank2, 1.5 ) } ],
    [ tank_step => sub { $_[0]->( $tank, 2, 0.01, 60 ) } ], [ tank_step => sub { $_[0]->( $tank2, 1, -0.005, 120 ) } ],
    [ pattern_factor => sub { $_[0]->( [ 0.8, 1.2, 1 ], 3600, 5000 ) } ], [ pattern_factor => sub { $_[0]->( [ 0.8, 1.2, 1 ], 3600, 100 ) } ],
    [ curve_tank_volume => sub { $_[0]->( $curve, 1.5 ) } ], [ curve_tank_volume => sub { $_[0]->( $curve, 2.5 ) } ],
    [ curve_tank_level => sub { $_[0]->( $curve, 20 ) } ], [ curve_tank_level => sub { $_[0]->( $curve, 30 ) } ],
    [ tank_fill_time => sub { $_[0]->( $tank, 2, 0.01 ) } ], [ tank_fill_time => sub { $_[0]->( $tank2, 1, 0.02 ) } ],
    [ curve_tank_fill_time => sub { $_[0]->( $curve, 1.5, 0.01 ) } ], [ curve_tank_fill_time => sub { $_[0]->( $curve, 0.5, 0.02 ) } ],
    [ curve_tank_step => sub { $_[0]->( $curve, 1.5, 0.01, 60 ) } ], [ curve_tank_step => sub { $_[0]->( $curve, 2, -0.01, 120 ) } ],
    [ eps_run => sub { eps( $_[1], $net, [ 4, 2, 2, 0 ] ) } ], [ eps_run => sub { eps( $_[1], $net2, [ 8, 2, 4, 3 ] ) } ],
);
my %want = (
);
my %index;
for my $case (@cases) {
    my ( $name, $run ) = @{$case}; my $i = $index{$name}++;
    for my $s ( q{}, '_f32' ) {
        my $got = $run->( fn( $name, $s ), $s ); my $pack = $s ? 'f>*' : 'd>*';
        my $hex = unpack 'H*', pack $pack, ref $got ? @{$got} : $got;
        if ( $ENV{P3_PROBE} ) { print "$name:$i$s $hex\n"; next; }
        is( $hex, $want{"$name:$i$s"}, "$name$s input $i Rust bits" );
    }
}
my $bad_tank = { %{$tank}, diameter => 0 };
my $eps_model = { %{$net}, law => $law, pattern => [1], pattern_step => 3600, hydraulic_step => 3600, steps => 2 };
my @errors = (
    [ manning_loss => [ 0.05, 100, 0, 0.013 ] ], [ minor_loss => [ 0.05, 0, 2.5 ] ],
    [ pipe_loss => [ $law, { %{$pipe}, diameter => 0 }, 0.05 ] ], [ pump_curve_one_point => [ 0, 30 ] ],
    [ tank_area => [$bad_tank] ], [ curve_tank_level => [ [ [ 0, 0 ] ], 1 ] ],
    [ eps_run => [ $eps_model,
        { tolerance => 1e-8, max_iterations => 100 }, { work => [ (0) x 4 ] }, { heads => [0], flows => [ 0, 0 ], levels => [] } ] ],
);
for my $entry (@errors) {
    my ( $name, $args ) = @{$entry}; my $error = dies { fn( $name, q{} )->( @{$args} ) };
    if ( $ENV{P3_PROBE} ) { print "ERR $name ", ref $error, ' ', $error->status, ' ', $error->field, ' ', $error->reason, "\n"; next; }
    isa_ok( $error, 'Math::RiceMath::FluidNetwork::Error::InvalidInput' ); is( $error->kind_name, 'invalid_input', "$name kind" );
    ok( length $error->field, "$name field" ); ok( length $error->reason, "$name reason" );
}
# Given POD, when exports are inspected, then every public name is documented.
open my $pod, '<', "$FindBin::Bin/../lib/Math/RiceMath/FluidNetwork.pm" or croak "POD: $!";
my $text = do { local $/ = undef; <$pod> }; close $pod or croak "POD: $!";
is( scalar @Math::RiceMath::FluidNetwork::EXPORT_OK, 68, '68 exports' );
for my $name (@Math::RiceMath::FluidNetwork::EXPORT_OK) { like( $text, qr/\b\Q$name\E\b/msx, "$name POD" ); }
#>>>
done_testing;
1;
