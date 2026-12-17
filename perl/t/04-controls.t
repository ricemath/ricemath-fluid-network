package main;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::FluidNetwork ();

plan skip_all => 'native library not found'
    if !eval { Math::RiceMath::FluidNetwork::library_path(); 1 };

# Records of two simple controls and one rule; every number is a test number.
my @simple = ( 0, 1, 0, 0, 0, 0, 30, 1, 2, 5, 2, 0, 0, 10 );
my @rules  = ( 1, 3, 1, 1, 0, 0, 3,  0, 1, 0, 1, 1, 0 );

for my $suffix ( q{}, '_f32' ) {
    my $time     = Math::RiceMath::FluidNetwork->can("controls_apply_time$suffix");
    my $pressure = Math::RiceMath::FluidNetwork->can("controls_apply_pressure$suffix");
    my $rule     = Math::RiceMath::FluidNetwork->can("controls_apply_rules$suffix");

    # Given a time control at 10 s, when apply_time runs, then link 1 takes the setting.
    my $links   = [ 1, 1, 1, 2 ];
    my $changed = $time->( [0], [50], \@simple, \@rules, 5, 1, 10, $links );
    is( [ $changed, $links->[3] ], [ 1, 5 ], "apply_time$suffix" );

    # Given a pressure above the limit, when apply_pressure runs, then link 0 closes.
    $links   = [ 1, 1, 1, 2 ];
    $changed = $pressure->( [0], [50], \@simple, \@rules, [40], $links );
    is( [ $changed, $links->[0] ], [ 1, 0 ], "apply_pressure$suffix" );

    # Given the rule, when apply_rules runs, then links are read only and next has the result.
    my @before = ( 1, 1, 1, 2 );
    my $next   = [ 0, 0, 0, 0 ];
    $rule->( [0], [50], \@simple, \@rules, [40], 10, \@before, $next );
    is( \@before,        [ 1, 1, 1, 2 ], "apply_rules$suffix keeps links" );
    is( scalar @{$next}, 4,              "apply_rules$suffix next size" );
}
done_testing;
1;
