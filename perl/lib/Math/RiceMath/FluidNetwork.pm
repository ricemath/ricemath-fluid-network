package Math::RiceMath::FluidNetwork;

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

__END__

=head1 NAME

Math::RiceMath::FluidNetwork - Perl binding of the ricemath fluid network C library

=head1 SYNOPSIS

    use Math::RiceMath::FluidNetwork ();
    print $Math::RiceMath::FluidNetwork::VERSION, "\n";

=head1 DESCRIPTION

This dist binds the C library built by the C<capi/> crate with L<FFI::Platypus>.
Functions accept positional arguments, with array references for numeric slices
and hash references for models and options. The C library performs validation.
Numeric pairs are array references; counts, options and solver statistics are hash
references. Mutable array arguments are updated after success. Model records use
the C header field names; networks contain junctions, fixed and pipes arrays.
Input tables contain the eight arrays named in the C header. All ID strings are
copied before the input buffer is released. Callbacks return [loss, derivative].

=head1 FUNCTIONS

=head2 emitter_flow / emitter_flow_f32

C<emitter_flow(coefficient, exponent, pressure)>. The twin uses single precision.

=head2 pressure_demand / pressure_demand_f32

C<pressure_demand(required, p_min, p_required, pressure, exponent)>. The twin uses single precision.

=head2 ldlt_solve / ldlt_solve_f32

C<ldlt_solve(a, b)>. The twin uses single precision.

=head2 work_len / work_len_f32

C<work_len(junctions, pipes)>. The twin uses single precision.

=head2 check_slices / check_slices_f32

C<check_slices(net, work, heads, flows)>. The twin uses single precision.

=head2 reynolds / reynolds_f32

C<reynolds(q, diameter, viscosity)>. The twin uses single precision.

=head2 darcy_friction_factor / darcy_friction_factor_f32

C<darcy_friction_factor(re, rel_roughness)>. The twin uses single precision.

=head2 darcy_weisbach_loss / darcy_weisbach_loss_f32

C<darcy_weisbach_loss(q, length, diameter, roughness, viscosity)>. The twin uses single precision.

=head2 colebrook_friction_factor / colebrook_friction_factor_f32

C<colebrook_friction_factor(re, rel_roughness)>. The twin uses single precision.

=head2 churchill_friction_factor / churchill_friction_factor_f32

C<churchill_friction_factor(re, rel_roughness)>. The twin uses single precision.

=head2 haaland_friction_factor / haaland_friction_factor_f32

C<haaland_friction_factor(re, rel_roughness)>. The twin uses single precision.

=head2 gga_solve / gga_solve_f32

C<gga_solve(net, loss, options, work, heads, flows)>. The twin uses single precision.

=head2 hazen_williams_resistance / hazen_williams_resistance_f32

C<hazen_williams_resistance(length, diameter, c)>. The twin uses single precision.

=head2 hazen_williams_loss / hazen_williams_loss_f32

C<hazen_williams_loss(q, length, diameter, c)>. The twin uses single precision.

=head2 inp_counts / inp_counts_f32

C<inp_counts(text)>. The twin uses single precision.

=head2 inp_read / inp_read_f32

C<inp_read(text, tables)>. The twin uses single precision.

=head2 flow_unit_factor / flow_unit_factor_f32

C<flow_unit_factor(units)>. The twin uses single precision.

=head1 ERRORS

Nonzero C status throws a subclass of L<Math::RiceMath::FluidNetwork::Error>
with the per-call detail. A missing library throws LibraryNotFound and names the
environment path and repository fallback. A callback exception is caught at the
FFI boundary and rethrown unchanged after C returns.

=head1 LICENSE

MIT OR Apache-2.0

=cut
