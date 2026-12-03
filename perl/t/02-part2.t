use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::FluidNetwork ();

# Given the part 2 API, when loaded, then every function and twin is exported.
my @names = qw(emitter_flow pressure_demand ldlt_solve work_len check_slices reynolds
    darcy_friction_factor darcy_weisbach_loss colebrook_friction_factor
    churchill_friction_factor haaland_friction_factor gga_solve
    hazen_williams_resistance hazen_williams_loss inp_counts inp_read flow_unit_factor);
for my $name (@names) {
    for my $suffix ( q{}, '_f32' ) {
        ok( Math::RiceMath::FluidNetwork->can( $name . $suffix ), "$name$suffix exists" );
    }
}
is( scalar @Math::RiceMath::FluidNetwork::EXPORT_OK, 34, '34 exports' );
done_testing;
