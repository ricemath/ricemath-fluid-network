package main;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::FluidNetwork
    qw(inp_times_read inp_pattern_read inp_curve_read inp_length_factor inp_diameter_factor);

plan skip_all => 'native library not found'
    if !eval { Math::RiceMath::FluidNetwork::library_path(); 1 };

# Given a unit code, when the factors are read, then they follow the exact unit definitions.
is( inp_length_factor(1),   0.3048, 'length factor of GPM' );
is( inp_diameter_factor(1), 0.0254, 'diameter factor of GPM' );
is( inp_length_factor(5),   1,      'length factor of LPS' );

# Given a pattern in the text, when it is read, then the multipliers come back in order.
is( inp_pattern_read( "[PATTERNS]\nP1 1 2 3\n", 'P1', 8 ), [ 1, 2, 3 ], 'pattern' );
is( inp_pattern_read( "[PATTERNS]\nP1 1 2 3\n", 'Q',  8 ), [],          'absent pattern' );
is( inp_curve_read( "[CURVES]\nC1 1 2\nC1 3 4\n", 'C1', 8 ), [ [ 1, 2 ], [ 3, 4 ] ], 'curve' );

# Given an empty TIMES section, when it is read, then the defaults apply.
is( inp_times_read(q{}),
    { duration => 0, hydraulic_step => 3600, pattern_step => 3600 },
    'times defaults'
);
done_testing;
1;
