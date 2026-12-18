package main;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::FluidNetwork ();

plan skip_all => 'native library not found'
    if !eval { Math::RiceMath::FluidNetwork::library_path(); 1 };

# All numbers are test numbers. Expected values come from the formulas in the Rust docs.
my $rhw = Math::RiceMath::FluidNetwork->can('hazen_williams_loss_rhw');
my $cw  = Math::RiceMath::FluidNetwork->can('darcy_weisbach_loss_cw');
my $pcg = Math::RiceMath::FluidNetwork->can('sparse_pcg_solve');

# Given q, L, d, C, when RHW runs, then h and dh/dq follow the rounded formula.
my ( $q, $len, $d, $c ) = ( 0.1, 1000, 0.3, 130 );
my $r   = 10.67 * $len / ( $c**1.852 * $d**4.87 );
my $got = $rhw->( $q, $len, $d, $c );
ok( abs( $got->[0] - $r * $q**1.852 ) < 1e-9 * $got->[0],         'rhw head' );
ok( abs( $got->[1] - 1.852 * $r * $q**0.852 ) < 1e-9 * $got->[1], 'rhw slope' );
is( $rhw->( -$q, $len, $d, $c )->[0], -$got->[0], 'rhw sign' );
ok( dies { $rhw->( $q, 0, $d, $c ) }, 'rhw rejects length 0' );

# Given a laminar flow, when CW runs, then h = 32 nu L q / (g d^2 A) per the linear law.
my $lam  = $cw->( 0.0001, 500, 0.3, 1e-4, 1e-6 );
my $area = 3.14159265358979 * 0.3**2 / 4;
my $g    = 32 * 1e-6 * ( 500 / 0.3 ) / ( 9.80665 * 0.3 * $area );
ok( abs( $lam->[0] - $g * 0.0001 ) < 1e-9 * $lam->[0], 'cw laminar head' );
ok( abs( $lam->[1] - $g ) < 1e-9 * $g,                 'cw laminar slope' );
my $turb = $cw->( 0.1, 500, 0.3, 1e-4, 1e-6 );
ok( $turb->[0] > 0 && $turb->[1] > 0,          'cw turbulent positive' );
ok( dies { $cw->( 0.1, 500, 0.3, -1, 1e-6 ) }, 'cw rejects roughness' );

# Given a 2 x 2 SPD system, when PCG runs, then A x = b and the iteration count is returned.
for my $suffix ( q{}, '_f32' ) {
    my $f  = Math::RiceMath::FluidNetwork->can("sparse_pcg_solve$suffix");
    my $x  = [ 0, 0 ];
    my $it = $f->( [ 0, 2, 4 ], [ 0, 1, 0, 1 ], [ 4, 1, 1, 3 ], [ 1, 2 ], $x, 1e-5, 10 );
    ok( $it >= 1, "pcg$suffix iterations" );
    ok( abs( 4 * $x->[0] + $x->[1] - 1 ) < 1e-4 && abs( $x->[0] + 3 * $x->[1] - 2 ) < 1e-4,
        "pcg$suffix solution" );
    ok( dies { $f->( [ 0, 2, 4 ], [ 0, 1, 0, 1 ], [ 4, 1, 1, 3 ], [ 1, 2 ], [ 0, 0 ], 1e-5, 0 ) },
        "pcg$suffix rejects max_iter 0" );
}
done_testing;
1;
