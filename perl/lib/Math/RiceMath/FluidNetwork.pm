package Math::RiceMath::FluidNetwork;

#<<<
use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK;
use Math::RiceMath::FluidNetwork::FFI ();
my @functions = (
    [ emitter_flow => 'coefficient exponent pressure', 'pair' ],
    [ pressure_demand => 'required p_min p_required pressure exponent', 'pair' ],
    [ ldlt_solve => 'a b', 'ldlt' ], [ work_len => 'junctions pipes', 'size' ],
    [ check_slices => 'net work heads flows', 'check' ],
    [ reynolds => 'q diameter viscosity', 'scalar' ],
    [ darcy_friction_factor => 're rel_roughness', 'scalar' ],
    [ darcy_weisbach_loss => 'q length diameter roughness viscosity', 'pair' ],
    [ colebrook_friction_factor => 're rel_roughness', 'pair' ],
    [ churchill_friction_factor => 're rel_roughness', 'scalar' ],
    [ haaland_friction_factor => 're rel_roughness', 'scalar' ],
    [ gga_solve => 'net loss options work heads flows', 'gga' ],
    [ hazen_williams_resistance => 'length diameter c', 'scalar' ],
    [ hazen_williams_loss => 'q length diameter c', 'pair' ],
    [ inp_counts => 'text', 'counts' ], [ inp_read => 'text tables', 'read' ],
    [ flow_unit_factor => 'units', 'scalar' ],
);
for my $row (@functions) {
    for my $single ( 0, 1 ) {
        my $name = $row->[0] . ( $single ? '_f32' : q{} );
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Symbol installation uses fixed API names.
    no strict 'refs';
        *{$name} = sub { return Math::RiceMath::FluidNetwork::FFI::invoke( @{$row}, $single, @_ ); };
        push @EXPORT_OK, $name;
    }
}

1;
#>>>
__END__

=head1 NAME

Math::RiceMath::FluidNetwork - Perl binding of the ricemath fluid network C library

=head1 DESCRIPTION

Positional arguments use array references for slices and hash references for
models/options with C header field names. Networks hold junctions, fixed and pipes.
Tables hold the eight arrays named in the header (hash placeholders size outputs).
Numeric pairs return array references; counts, options and statistics return hash
references. Mutable arrays and tables change on success. IDs are copied. Loss
callbacks return [loss, derivative]. Both precisions use the C library validation.

=head1 FUNCTIONS

=over

=item emitter_flow / emitter_flow_f32(coefficient, exponent, pressure)

=item pressure_demand / pressure_demand_f32(required, p_min, p_required, pressure, exponent)

=item ldlt_solve / ldlt_solve_f32(a, b)

=item work_len / work_len_f32(junctions, pipes)

=item check_slices / check_slices_f32(net, work, heads, flows)

=item reynolds / reynolds_f32(q, diameter, viscosity)

=item darcy_friction_factor / darcy_friction_factor_f32(re, rel_roughness)

=item darcy_weisbach_loss / darcy_weisbach_loss_f32(q, length, diameter, roughness, viscosity)

=item colebrook_friction_factor / colebrook_friction_factor_f32(re, rel_roughness)

=item churchill_friction_factor / churchill_friction_factor_f32(re, rel_roughness)

=item haaland_friction_factor / haaland_friction_factor_f32(re, rel_roughness)

=item gga_solve / gga_solve_f32(net, loss, options, work, heads, flows)

=item hazen_williams_resistance / hazen_williams_resistance_f32(length, diameter, c)

=item hazen_williams_loss / hazen_williams_loss_f32(q, length, diameter, c)

=item inp_counts / inp_counts_f32(text)

=item inp_read / inp_read_f32(text, tables)

=item flow_unit_factor / flow_unit_factor_f32(units)

=back

=head1 ERRORS

Nonzero C status throws a subclass of L<Math::RiceMath::FluidNetwork::Error>
with the per-call detail. A missing library throws LibraryNotFound and names the
environment path and repository fallback. A callback exception is caught at the
FFI boundary and rethrown unchanged after C returns.

=head1 LICENSE

MIT OR Apache-2.0

=cut
