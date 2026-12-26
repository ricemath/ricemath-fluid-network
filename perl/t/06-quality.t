package main;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::FluidNetwork ();
use Carp                         qw(croak);

plan skip_all => 'native library not found'
    if !eval { Math::RiceMath::FluidNetwork::library_path(); 1 };

my $pm = 'Math::RiceMath::FluidNetwork';
sub fn { my ($name) = @_; return $pm->can($name) || croak "missing $name"; }

sub close_to {
    my ( $got, $want, $label ) = @_;
    return ok( abs( $got - $want ) <= 1e-9 * abs($want), $label ) || diag("$got vs $want");
}

# Test numbers. Expected values are the closed forms of tests/quality.rs and tests/tank_event.rs.
my $ln2   = log 2;
my $pi    = 4 * atan2 1, 1;
my $tank  = { elevation => 0, init_level => 1, min_level => 0, max_level => 4, diameter => 2 };
my $area  = $pi * 4 / 4;
my $curve = [ [ 0, 0 ], [ 1, 2 ], [ 2, 8 ], [ 4, 32 ] ];

# Given a half life, when bulk_decay runs, then the value halves.
close_to( fn('bulk_decay')->( 8, $ln2 / 3, 3 ), 4, 'bulk_decay half' );
is( fn('bulk_decay')->( 5, 0, 100 ), 5, 'bulk_decay k 0' );
ok( dies { fn('bulk_decay')->( 1, 1, -1 ) }, 'bulk_decay rejects negative time' );

# Given equal rates, when wall_rate_first_order runs, then the result is kf / r.
close_to( fn('wall_rate_first_order')->( 2e-6, 2e-6, 0.05 ), 4e-5, 'wall rate' );
ok( dies { fn('wall_rate_first_order')->( 1, 0, 1 ) }, 'wall rate rejects kf 0' );

# Given flows and concentrations, when node_mix runs, then it is the flow weighted mean.
close_to( fn('node_mix')->( [ 1, 3 ], [ 10, 20 ] ), 17.5, 'node_mix' );
is( fn('node_mix')->( [ 0, 2 ], [ 99, 4 ] ), 4, 'node_mix zero flow ignored' );
ok( dies { fn('node_mix')->( [ 0, 0 ], [ 1, 2 ] ) }, 'node_mix rejects no flow' );
ok( dies { fn('node_mix')->( [1], [ 1, 2 ] ) }, 'node_mix rejects different lengths' );

# Given a pipe, when the travel time and the lag step run, then the front is at the outlet at T.
my $t = fn('pipe_travel_time')->( 200, 0.5, 0.05 );
close_to( $t, 200 * $pi * 0.0625 / 0.05,                              'pipe_travel_time' );
close_to( fn('pipe_step_outlet_lag')->( 0, 4, $ln2 / $t, $t, $t ), 2, 'pipe_step_outlet_lag at T' );
is( fn('pipe_step_outlet_lag')->( 0, 4, $ln2 / $t, $t, $t * 0.999 ),
    0, 'pipe_step_outlet_lag before T' );
ok( dies { fn('pipe_travel_time')->( 1, 1, 0 ) }, 'pipe_travel_time rejects flow 0' );

# Given a constant volume, when tank_cmix_step runs, then C = Cin + (C0 - Cin) exp(-Q t / V).
close_to( fn('tank_cmix_step')->( 50, 2, 10, 0.5, 0.5, 100 ), 10 - 8 * exp(-1), 'tank_cmix_step' );
ok( dies { fn('tank_cmix_step')->( 0, 2, 10, 0.5, 0.5, 100 ) }, 'tank_cmix_step rejects volume 0' );

# Given two segments, when the FIFO and LIFO outflows run, then the oldest or the newest water leaves first.
close_to( fn('tank_fifo_outflow')->( [ 10, 10 ], [ 1, 3 ], 15 ), ( 10 * 1 + 5 * 3 ) / 15, 'fifo' );
close_to( fn('tank_lifo_outflow')->( [ 10, 10 ], [ 1, 3 ], 15 ), ( 10 * 3 + 5 * 1 ) / 15, 'lifo' );
ok( dies { fn('tank_fifo_outflow')->( [1], [ 1, 2 ], 1 ) }, 'fifo rejects different lengths' );
ok( dies { fn('tank_lifo_outflow')->( [1], [1], -1 ) }, 'lifo rejects negative volume' );

# Given a fill, when the event time runs, then it is the volume gap over the inflow.
close_to(
    fn('tank_event_time_lin')->( $tank, 1, 4, 0.02 ),
    ( 4 - 1 ) * $area / 0.02,
    'tank event time'
);
is( fn('tank_event_time_lin')->( $tank, 1, 3, 0 ), undef, 'no event at zero inflow' );

is( fn('tank_event_time_lin')->( $tank, 1, 3, -0.1 ), undef, 'no event away from target' );

ok( dies { fn('tank_event_time_lin')->( $tank, 1, 3, 'NaN' + 0 ) }, 'tank event rejects NaN' );
close_to( fn('curve_tank_event_time_lin')->( $curve, 1, 2, 3 ), 2, 'curve event time' );

close_to( fn('curve_tank_event_time_lin')->( $curve, 2, 0, -2 ), 4, 'curve event time drain' );

is( fn('curve_tank_event_time_lin')->( $curve, 1, 3, -1 ), undef, 'curve no event' );

ok( dies { fn('curve_tank_event_time_lin')->( $curve, 1, 3, 'NaN' + 0 ) },
    'curve event rejects NaN' );

# Given a step and an event, when event_step runs, then the shorter one is returned.
is( fn('event_step')->( 10, 4,  1 ), 4,  'event_step event first' );
is( fn('event_step')->( 10, 20, 1 ), 10, 'event_step step first' );
is( fn('event_step')->( 10, 0,  0 ), 10, 'event_step no event' );
ok( dies { fn('event_step')->( 0, 0, 0 ) }, 'event_step rejects dt 0' );

# Given the f32 forms, when they run, then they agree with the f64 forms to single precision.
for my $row (
    [ bulk_decay            => 8,    0.2,  3 ],
    [ wall_rate_first_order => 2e-6, 2e-6, 0.05 ],
    [ pipe_travel_time      => 200,  0.5,  0.05 ],
    [ tank_cmix_step        => 50,   2,    10, 0.5, 0.5, 100 ],
    [ event_step            => 10,   4,    1 ]
    )
{
    my ( $name, @args ) = @{$row};
    my ( $d,    $s )    = ( fn($name)->(@args), fn("${name}_f32")->(@args) );
    ok( abs( $d - $s ) <= 1e-5 * abs($d), "${name}_f32 agrees" );
}
{
    my ( $d, $s )
        = ( fn('node_mix')->( [ 1, 3 ], [ 10, 20 ] ),
        fn('node_mix_f32')->( [ 1, 3 ], [ 10, 20 ] ) );
    ok( abs( $d - $s ) <= 1e-5 * $d, 'node_mix_f32 agrees' );
}

# Given a measured input, when a function with an uncertainty form runs, then value, std_dev and gradient return.
{
    my $r = fn('bulk_decay')->( { value => 8, std_dev => 0.1 }, 0.2, 3 );
    close_to( $r->{value}, 8 * exp(-0.6), 'bulk_decay measured value' );
    ok( $r->{std_dev} > 0 && @{ $r->{gradient} } == 3, 'bulk_decay measured spread and gradient' );
    ok( dies { fn('bulk_decay')->( { value => 8, std_dev => 0.1 }, 0.2, -3 ) },
        'bulk_decay measured rejects negative time' );
}
done_testing;
1;
