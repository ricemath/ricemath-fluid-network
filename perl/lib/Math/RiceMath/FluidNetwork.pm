package Math::RiceMath::FluidNetwork;
#<<<
use strict; use warnings; use Exporter 'import';
our $VERSION   = 'v0.1.2';
use File::Basename qw(dirname);
use File::Spec ();
use Carp qw(croak);
my $module_file = File::Spec->rel2abs(__FILE__);

sub library_names {
    my ($platform) = @_;
    return qw(ricemath_fluid_network_capi.dll libricemath_fluid_network_capi.dll)
        if $platform eq 'MSWin32';
    return ('libricemath_fluid_network_capi.dylib') if $platform eq 'darwin';
    return ('libricemath_fluid_network_capi.so');
}

sub _scan_libraries {
    my ($names, @directories) = @_;
    for my $directory (@directories) {
        next if !defined $directory || !length $directory || ref $directory;
        for my $name (@{$names}) {
            my $path = File::Spec->catfile($directory, $name);
            return $path if -f $path;
        }
    }
    return;
}

sub _library_missing {
    my ($location, $names, $fallback) = @_;
    croak bless { message => "Library not found: $location; "
        . 'set RICEMATH_FLUIDNETWORK_LIB; expected ' . join(', ', @{$names})
        . "; fallback=$fallback; https://github.com/ricemath/ricemath-fluid-network/releases" },
        'Math::RiceMath::FluidNetwork::Error::LibraryNotFound';
}

sub library_path {
    my @names = library_names($^O);
    my $root = dirname($module_file);
    $root = dirname($root) for 1 .. 4;
    my $fallback = File::Spec->catdir($root, 'target', 'release');
    for my $variable (qw(RICEMATH_FLUIDNETWORK_LIB RICEMATH_FLUID_NETWORK_LIB)) {
        my $path = $ENV{$variable};
        next if !defined $path || !length $path;
        return $path if -f $path;
        _library_missing("$variable=$path", \@names, $fallback);
    }
    my @alien = eval { require Alien::RiceMath; Alien::RiceMath->dynamic_libs(); };
    for my $path (@alien) {
        return $path if defined $path && -f $path;
    }
    my @shares = map { File::Spec->catdir($_, 'auto', 'share', 'dist',
        'Math-RiceMath-FluidNetwork') } grep { !ref $_ } @INC;
    my $path = _scan_libraries(\@names, @shares);
    return $path if defined $path;
    my $checked = eval { require FFI::CheckLib;
        FFI::CheckLib::find_lib(lib => 'ricemath_fluid_network_capi'); };
    return $checked if defined $checked && -f $checked;
    my $variable = $^O eq 'MSWin32' ? 'PATH'
        : $^O eq 'darwin' ? 'DYLD_LIBRARY_PATH' : 'LD_LIBRARY_PATH';
    my $separator = $^O eq 'MSWin32' ? qr/;/msx : qr/:/msx;
    my @directories = split $separator, $ENV{$variable} // q{};
    $path = _scan_libraries(\@names, @directories,
        '/usr/local/lib', '/usr/lib', '/opt/homebrew/lib', $fallback);
    return $path if defined $path;
    _library_missing('automatic discovery', \@names, $fallback);
    return;
}

our @EXPORT_OK; use Math::RiceMath::FluidNetwork::FFI (); my @functions = (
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
    [ hazen_williams_loss_rhw => 'q length diameter c', 'pair' ],
    [ darcy_weisbach_loss_cw => 'q length diameter roughness viscosity', 'pair' ],
    [ sparse_pcg_solve => 'row_ptr col val b x tol max_iter', 'pcg' ],
    [ inp_counts => 'text', 'counts' ], [ inp_read => 'text tables', 'read' ],
    [ flow_unit_factor => 'units', 'scalar' ],
    [ inp_length_factor => 'units', 'scalar' ], [ inp_diameter_factor => 'units', 'scalar' ],
    [ inp_times_read => 'text', 'section' ], [ inp_pattern_read => 'text id capacity', 'section' ],
    [ inp_curve_read => 'text id capacity', 'section' ], [ inp_pump_read => 'text index', 'section' ],
    [ inp_valve_read => 'text index', 'section' ],
    [ manning_loss => 'q length diameter n', 'pair' ], [ minor_loss => 'q diameter k', 'pair' ],
    [ pipe_loss => 'law pipe q', 'pair' ],
    [ pump_curve_one_point => 'flow head', 'trio' ], [ pump_curve_three_points => 'points', 'trio' ],
    [ pump_gain => 'curve speed q', 'pair' ], [ pump_flow_at_head => 'curve speed head', 'pair' ],
    [ tank_area => 'tank', 'scalar' ], [ tank_volume => 'tank level', 'scalar' ],
    [ tank_step => 'tank level inflow dt', 'scalar' ], [ pattern_factor => 'factors step time', 'scalar' ],
    [ curve_tank_volume => 'curve level', 'scalar' ], [ curve_tank_level => 'curve volume', 'scalar' ],
    [ tank_fill_time => 'tank level inflow', 'scalar' ], [ curve_tank_fill_time => 'curve level inflow', 'scalar' ],
    [ curve_tank_step => 'curve level inflow dt', 'scalar' ],
    [ bulk_decay => 'c0 k time', 'scalar' ], [ wall_rate_first_order => 'kw kf radius', 'scalar' ],
    [ node_mix => 'flows concs', 'arrays' ], [ pipe_travel_time => 'length diameter flow', 'scalar' ],
    [ pipe_step_outlet_lag => 'c_old c_new k travel_time time', 'scalar' ],
    [ tank_cmix_step => 'volume conc c_in inflow outflow dt', 'scalar' ],
    [ tank_fifo_outflow => 'volumes concs out_volume', 'arrays' ], [ tank_lifo_outflow => 'volumes concs out_volume', 'arrays' ],
    [ tank_event_time_lin => 'tank level target inflow', 'event' ],
    [ curve_tank_event_time_lin => 'curve level target inflow', 'event' ],
    [ event_step => 'dt event has_event', 'scalar' ],
    [ eps_run => 'model options buffers results', 'eps' ],
    [ eps_run_curve_euler => 'model curves options buffers results', 'epscurve' ],
    [ eps_run_curve_trap => 'model curves options buffers results', 'epscurve' ],
    [ controls_apply_time => 'elevations fixed simple rules previous has_previous time links', 'controls' ],
    [ controls_apply_pressure => 'elevations fixed simple rules heads links', 'controls' ],
    [ controls_apply_rules => 'elevations fixed simple rules heads time links next', 'controls' ],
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

Math::RiceMath::FluidNetwork - Calculate pipe flows, head losses, pump gains and tank levels

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::FluidNetwork qw(reynolds hazen_williams_loss emitter_flow);

    printf "reynolds: %.6f\n", reynolds(0.05, 0.3, 1e-6);
    my $loss = hazen_williams_loss(0.05, 100, 0.3, 130);
    printf "loss: %.6f slope: %.6f\n", @{$loss};
    my $emitter = emitter_flow(0.5, 0.5, 20);
    printf "flow: %.6f slope: %.6f\n", @{$emitter};

=head1 DESCRIPTION

This library calculates flows, heads, losses and levels in hydraulic models. It calls the verified Rust core through the ricemath-fluid-network-capi C shared library via L<FFI::Platypus>. The binding contains no hydraulic formulas. Results describe the model. They do not assess network adequacy. Arguments are positional. Units are SI: lengths and heads in m, flows in m^3/s, and times in s. Numeric slices, pairs and triples are array references. Records are hash references. Mutable buffers change only after native success. Input file IDs become copied Perl strings. Input file values keep their units. A network has C<junctions>, C<fixed> and C<pipes> arrays. Junctions have C<elevation> and C<demand>. Fixed-head nodes have C<head>. Node indices start at zero. Junctions come before fixed-head nodes. A pipe has C<start>, C<end>, C<length>, C<diameter>, C<roughness>, C<minor_loss> and C<open> (0 or 1). Positive flow goes from C<start> to C<end>. Lengths, diameters and roughness are positive and finite. Minor loss is finite and nonnegative. Pipe endpoints must be distinct valid node indices. A network needs at least one fixed-head node. Elevations, demands and heads must be finite. Negative demand represents inflow. A tank has C<elevation>, C<init_level>, C<min_level>, C<max_level> and C<diameter>. All fields must be finite. Levels satisfy C<< 0 <= min_level <= init_level <= max_level >>. Diameter must be positive. A volume curve is an array of at least two C<[level, volume]> pairs. Both coordinates must be finite, nonnegative and strictly increasing. A law has C<kind> (0 Hazen-Williams, 1 Darcy-Weisbach, 2 Manning) and C<viscosity>. Roughness means C, wall roughness in m, or Manning n for the selected law. Options have a positive finite C<tolerance> and a positive integer C<max_iterations>. Allocate result buffers before a solver call. C<work_len> gives work capacity.

=head1 INSTALLATION

Use Perl 5.20 or later and FFI::Platypus 2.00 or later. Install a prebuilt ricemath-fluid-network-capi shared library from L<https://github.com/ricemath/ricemath-fluid-network/releases>. Set C<RICEMATH_FLUIDNETWORK_LIB> to its full file path. You can also install it in a system library directory. Then install the Perl module:

    cpanm Math::RiceMath::FluidNetwork

The native library and the Perl binding are separate installs. Native filenames end in C<.so> on Linux, C<.dylib> on macOS and C<.dll> on Windows. The older C<RICEMATH_FLUID_NETWORK_LIB> variable is also supported. A missing explicit path raises C<Math::RiceMath::FluidNetwork::Error::LibraryNotFound>. Discovery checks the explicit variables first, then optional Alien::RiceMath, installed share directories, optional FFI::CheckLib and platform library paths. It then checks standard library directories. The repository C<target/release> directory is the last fallback. Optional discovery modules are not required.

=head1 EXPORTS

Nothing is exported by default. Import names from C<@EXPORT_OK> explicitly:

    use Math::RiceMath::FluidNetwork qw(reynolds emitter_flow);

Each function below is in C<@EXPORT_OK>, including its C<_f32> form. You can also call a function with its full package name. C<Math::RiceMath::FluidNetwork::library_path()> returns the discovered filename. C<Math::RiceMath::FluidNetwork::library_names($platform)> returns native filenames for a Perl platform name. These helpers do not load the library and are not exported.

=head1 FUNCTIONS

Calls without a suffix use float64. The C<_f32> forms round floating inputs to float32. Each precision returns Perl numbers in the same containers. Import each example's functions before use. Single precision entries share their base function's domains, return type and errors. Replace the base name with the C<_f32> name in its example. See L</NUMBER TYPES AND ACCURACY>. All calls can throw LibraryNotFound. Wrong argument counts and malformed Perl containers can raise Perl exceptions before native validation. The longer examples use these records and buffers:

    my $tank = { elevation => 10, init_level => 2, min_level => 0.5, max_level => 5, diameter => 6 };
    my $pipe = { start => 1, end => 0, length => 100, diameter => 0.3, roughness => 130, minor_loss => 0, open => 1 };
    my $net = { junctions => [{ elevation => 0, demand => 0.01 }], fixed => [{ head => 50 }], pipes => [$pipe] };
    my $law = { kind => 0, viscosity => 0 };
    my $options = { tolerance => 1e-8, max_iterations => 50 };
    my ($work, $heads, $flows) = ([(0) x work_len(1, 1)], [0], [0]);

=head2 emitter_flow

Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit. B<Call:> C<emitter_flow($coefficient, $exponent, $pressure)>. B<Inputs:> C<coefficient>: flow in m^3/s at 1 m of pressure head. Finite and 0 or more. C<exponent>: power of the pressure, no unit. Finite and more than 0. C<pressure>: pressure head in m. Finite. Do not give Pa. B<Returns:> A pair [q, dq/dp]: the flow in m^3/s and its slope. A pressure of 0 or less gives 0 and 0. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = emitter_flow(0.5, 0.5, 20); >>

=head2 emitter_flow_f32

Single precision form of L</emitter_flow>. B<Call:> C<emitter_flow_f32($coefficient, $exponent, $pressure)>. B<Inputs:> See L</emitter_flow>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</emitter_flow>. B<Example:> C<< my $r = emitter_flow_f32(0.5, 0.5, 20); >>

=head2 pressure_demand

Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure. B<Call:> C<pressure_demand($required, $p_min, $p_required, $pressure, $exponent)>. B<Inputs:> C<required>: full demand in m^3/s. Finite and 0 or more. C<p_min>: pressure head in m at or below which the flow is 0. Finite. C<p_required>: pressure head in m at or above which the flow is the full demand. Finite and more than C<p_min>. C<pressure>: the pressure head in m. Finite. It is the fourth argument. C<exponent>: power for the range between the two limits, no unit. Finite and more than 0. B<Returns:> A pair [q, dq/dp]: the flow in m^3/s and its slope. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = pressure_demand(0.01, 0, 20, 10, 0.5); >>

=head2 pressure_demand_f32

Single precision form of L</pressure_demand>. B<Call:> C<pressure_demand_f32($required, $p_min, $p_required, $pressure, $exponent)>. B<Inputs:> See L</pressure_demand>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</pressure_demand>. B<Example:> C<< my $r = pressure_demand_f32(0.01, 0, 20, 10, 0.5); >>

=head2 ldlt_solve

Solves a symmetric positive definite linear system in place. B<Call:> C<ldlt_solve($a, $b)>. B<Inputs:> C<$a> is a flat row-major matrix array reference. It holds at least n*n values, where n is the length of array reference C<$b>. The lower triangle is used. Pivots must pass the native positivity test. B<Returns:> Undef. The factorization replaces C<$a>; the solution replaces C<$b>. B<Errors:> InvalidInput for a short matrix; Singular for a failed pivot. B<Example:> C<< my $a = [4, 1, 1, 3]; my $b = [1, 2]; ldlt_solve($a, $b); >>

=head2 ldlt_solve_f32

Single precision form of L</ldlt_solve>. B<Call:> C<ldlt_solve_f32($a, $b)>. B<Inputs:> See L</ldlt_solve>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</ldlt_solve>. B<Example:> C<< my $a = [4, 1, 1, 3]; my $b = [1, 2]; ldlt_solve_f32($a, $b); >>

=head2 work_len

Tells you how many values the work buffer of a network solve must hold. Use it before you call C<gga_solve>. B<Call:> C<work_len($junctions, $pipes)>. B<Inputs:> C<junctions>: the number of junctions. A count, 0 or more. C<pipes>: the number of pipes. A count, 0 or more. Keep both counts small enough that the result fits in the integer type. B<Returns:> The length of the work buffer, as a count of values. B<Errors:> No native domain error. B<Example:> C<< printf "work_len=%d\n", work_len( 3, 2 ); >>

=head2 work_len_f32

Single precision form of L</work_len>. B<Call:> C<work_len_f32($junctions, $pipes)>. B<Inputs:> See L</work_len>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</work_len>. B<Example:> C<< printf "work_len_f32=%d\n", work_len_f32( 3, 2 ); >>

=head2 check_slices

Checks that your buffers have the right sizes for a network solve. Use it to find a size mistake before you start the solve. B<Call:> C<check_slices($net, $work, $heads, $flows)>. B<Inputs:> C<net>: the network. Only the counts of junctions and pipes are used. C<work>: the work buffer. It holds at least C<work_len> values. A longer buffer is fine. C<heads>: one value for each junction. Fixed-head nodes are not counted. C<flows>: one value for each pipe. Closed pipes are counted. B<Returns:> Undef, when all sizes are right. B<Errors:> InvalidInput reports incorrect buffer lengths. B<Example:> C<< check_slices($net, $work, $heads, $flows); >>

=head2 check_slices_f32

Single precision form of L</check_slices>. B<Call:> C<check_slices_f32($net, $work, $heads, $flows)>. B<Inputs:> See L</check_slices>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</check_slices>. B<Example:> C<< check_slices_f32($net, $work, $heads, $flows); >>

=head2 reynolds

Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow. B<Call:> C<reynolds($q, $diameter, $viscosity)>. B<Inputs:> C<q>: flow in m^3/s. Finite. The sign is ignored. C<diameter>: inside diameter in m. Finite and more than 0. C<viscosity>: kinematic viscosity of the water in m^2/s. Finite and more than 0. Do not give dynamic viscosity. B<Returns:> The Reynolds number, no unit. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< printf "re=%.6f\n", reynolds(0.05, 0.3, 1e-6); >>

=head2 reynolds_f32

Single precision form of L</reynolds>. B<Call:> C<reynolds_f32($q, $diameter, $viscosity)>. B<Inputs:> See L</reynolds>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</reynolds>. B<Example:> C<< printf "re=%.6f\n", reynolds_f32(0.05, 0.3, 1e-6); >>

=head2 darcy_friction_factor

Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss. B<Call:> C<darcy_friction_factor($re, $rel_roughness)>. B<Inputs:> C<re>: Reynolds number, no unit. Finite and more than 0. C<rel_roughness>: wall roughness divided by diameter, no unit. Finite and 0 or more. Do not give the roughness in m. B<Returns:> The Darcy friction factor, no unit. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< printf "f=%.6f\n", darcy_friction_factor(200000, 0.0005); >>

=head2 darcy_friction_factor_f32

Single precision form of L</darcy_friction_factor>. B<Call:> C<darcy_friction_factor_f32($re, $rel_roughness)>. B<Inputs:> See L</darcy_friction_factor>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</darcy_friction_factor>. B<Example:> C<< printf "f=%.6f\n", darcy_friction_factor_f32(200000, 0.0005); >>

=head2 darcy_weisbach_loss

Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow. B<Call:> C<darcy_weisbach_loss($q, $length, $diameter, $roughness, $viscosity)>. B<Inputs:> C<q>: flow in m^3/s. Finite. C<length>: pipe length in m. Finite and more than 0. C<diameter>: inside diameter in m. Finite and more than 0. C<roughness>: wall roughness in m. Finite and 0 or more. Do not give mm or a relative value. C<viscosity>: kinematic viscosity in m^2/s. Finite and more than 0. B<Returns:> A pair [h, dh/dq]: the head loss in m and its slope. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = darcy_weisbach_loss(0.05, 100, 0.3, 0.00015, 1e-6); >>

=head2 darcy_weisbach_loss_f32

Single precision form of L</darcy_weisbach_loss>. B<Call:> C<darcy_weisbach_loss_f32($q, $length, $diameter, $roughness, $viscosity)>. B<Inputs:> See L</darcy_weisbach_loss>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</darcy_weisbach_loss>. B<Example:> C<< my $r = darcy_weisbach_loss_f32(0.05, 100, 0.3, 0.00015, 1e-6); >>

=head2 colebrook_friction_factor

Finds the Colebrook friction factor and its slope with respect to Reynolds number. B<Call:> C<colebrook_friction_factor($re, $rel_roughness)>. B<Inputs:> Reynolds number must be finite and at least 4000. Relative roughness must be finite and in [0, 1]. B<Returns:> An array reference C<[factor, derivative]> with no unit for the factor. B<Errors:> InvalidInput for a domain error; NoConvergence if iteration fails; NoValue for a nonfinite result. B<Example:> C<< my $r = colebrook_friction_factor(1e5, 0.0005); >>

=head2 colebrook_friction_factor_f32

Single precision form of L</colebrook_friction_factor>. B<Call:> C<colebrook_friction_factor_f32($re, $rel_roughness)>. B<Inputs:> See L</colebrook_friction_factor>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</colebrook_friction_factor>. B<Example:> C<< my $r = colebrook_friction_factor_f32(1e5, 0.0005); >>

=head2 churchill_friction_factor

Finds the Churchill friction factor. B<Call:> C<churchill_friction_factor($re, $rel_roughness)>. B<Inputs:> Reynolds number must be positive and finite. Relative roughness must be finite and in [0, 1]. B<Returns:> A Perl number with no unit. B<Errors:> InvalidInput for a domain error; NoValue for a nonfinite result. B<Example:> C<< my $f = churchill_friction_factor(1e5, 0.0005); >>

=head2 churchill_friction_factor_f32

Single precision form of L</churchill_friction_factor>. B<Call:> C<churchill_friction_factor_f32($re, $rel_roughness)>. B<Inputs:> See L</churchill_friction_factor>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</churchill_friction_factor>. B<Example:> C<< my $f = churchill_friction_factor_f32(1e5, 0.0005); >>

=head2 haaland_friction_factor

Estimates the turbulent friction factor with the Haaland formula. B<Call:> C<haaland_friction_factor($re, $rel_roughness)>. B<Inputs:> Reynolds number must be positive and finite. Relative roughness must be finite and in [0, 1]. B<Returns:> A Perl number with no unit. B<Errors:> InvalidInput for a domain error; NoValue for a nonpositive inverse square root or a nonfinite result. B<Example:> C<< my $f = haaland_friction_factor(1e5, 0.0005); >>

=head2 haaland_friction_factor_f32

Single precision form of L</haaland_friction_factor>. B<Call:> C<haaland_friction_factor_f32($re, $rel_roughness)>. B<Inputs:> See L</haaland_friction_factor>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</haaland_friction_factor>. B<Example:> C<< my $f = haaland_friction_factor_f32(1e5, 0.0005); >>

=head2 gga_solve

Finds the head at each junction and the flow in each pipe of a network, for one moment in time. Use it to see how water spreads in a network when the demands are known. B<Call:> C<gga_solve($net, $loss, $options, $work, $heads, $flows)>. B<Inputs:> C<net>: the network: junctions (elevation in m, demand in m^3/s), fixed-head nodes (head in m) and pipes. All values are finite and the pipe data are valid. C<loss>: a function that gives C<[h, dh/dq]> for a pipe and a flow, for example one that calls C<pipe_loss>. C<options>: the stop rule. C<tolerance> is finite and more than 0. C<max_iterations> is 1 or more. C<work>: C<work> holds at least C<work_len> values. Length as the meaning says. C<heads>: C<heads> holds one value for each junction. Length as the meaning says. C<flows>: C<flows> holds one value for each pipe. Length as the meaning says. B<Returns:> The heads in m and the flows in m^3/s in your buffers, with the number of rounds and the last change. The result is a hash ref with iterations and change. B<Errors:> InvalidInput, Singular, NoConvergence, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. Singular reports a disconnected junction or failed pivot. NoConvergence reports the iteration limit. B<Example:> C<< my $stats = gga_solve($net, sub { pipe_loss($law, $net->{pipes}[$_[0]], $_[1]) }, $options, $work, $heads, $flows); >>

=head2 gga_solve_f32

Single precision form of L</gga_solve>. B<Call:> C<gga_solve_f32($net, $loss, $options, $work, $heads, $flows)>. B<Inputs:> See L</gga_solve>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</gga_solve>. B<Example:> C<< my $stats = gga_solve_f32($net, sub { pipe_loss($law, $net->{pipes}[$_[0]], $_[1]) }, $options, $work, $heads, $flows); >>

=head2 hazen_williams_resistance

Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow. B<Call:> C<hazen_williams_resistance($length, $diameter, $c)>. B<Inputs:> C<length>: pipe length in m. Finite and more than 0. C<diameter>: inside diameter in m. Finite and more than 0. C<c>: Hazen-Williams roughness number, no unit. Finite and more than 0. B<Returns:> The resistance r, so that the loss is r times the flow to a power. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< printf "resistance=%.6f\n", hazen_williams_resistance(100, 0.3, 130); >>

=head2 hazen_williams_resistance_f32

Single precision form of L</hazen_williams_resistance>. B<Call:> C<hazen_williams_resistance_f32($length, $diameter, $c)>. B<Inputs:> See L</hazen_williams_resistance>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</hazen_williams_resistance>. B<Example:> C<< printf "resistance=%.6f\n", hazen_williams_resistance_f32(100, 0.3, 130); >>

=head2 hazen_williams_loss

Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value. B<Call:> C<hazen_williams_loss($q, $length, $diameter, $c)>. B<Inputs:> C<q>: flow in m^3/s. Finite. A negative value means the water flows the other way. C<length>: pipe length in m. Finite and more than 0. C<diameter>: inside diameter in m. Finite and more than 0. Do not give mm. C<c>: Hazen-Williams roughness number, no unit. Finite and more than 0. B<Returns:> A pair [h, dh/dq]: the head loss in m (it has the sign of the flow) and its slope (never below 0). B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = hazen_williams_loss(0.05, 100, 0.3, 130); >>

=head2 hazen_williams_loss_f32

Single precision form of L</hazen_williams_loss>. B<Call:> C<hazen_williams_loss_f32($q, $length, $diameter, $c)>. B<Inputs:> See L</hazen_williams_loss>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</hazen_williams_loss>. B<Example:> C<< my $r = hazen_williams_loss_f32(0.05, 100, 0.3, 130); >>

=head2 hazen_williams_loss_rhw

Tells you the head loss of a pipe with the rounded Hazen-Williams form, h = 10.67 L |q|^1.852 / (C^1.852 d^4.87). B<Call:> C<hazen_williams_loss_rhw($q, $length, $diameter, $c)>. B<Inputs:> C<q>: flow in m^3/s. Finite. C<length>: pipe length in m. Finite and more than 0. C<diameter>: inside diameter in m. Finite and more than 0. C<c>: Hazen-Williams roughness number, no unit. Finite and more than 0. B<Returns:> A pair [h, dh/dq]: the head loss in m (it has the sign of the flow) and its slope. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = hazen_williams_loss_rhw(0.1, 1000, 0.3, 130); >>

=head2 hazen_williams_loss_rhw_f32

Single precision form of L</hazen_williams_loss_rhw>. B<Call:> C<hazen_williams_loss_rhw_f32($q, $length, $diameter, $c)>. B<Inputs:> See L</hazen_williams_loss_rhw>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</hazen_williams_loss_rhw>. B<Example:> C<< my $r = hazen_williams_loss_rhw_f32(0.1, 1000, 0.3, 130); >>

=head2 darcy_weisbach_loss_cw

Tells you the head loss of a pipe with the Darcy-Weisbach law and the Colebrook-White friction factor. The flow is laminar below Reynolds number 2000, blended up to 4000, and Colebrook-White above. B<Call:> C<darcy_weisbach_loss_cw($q, $length, $diameter, $roughness, $viscosity)>. B<Inputs:> C<q>: flow in m^3/s. Finite. C<length>: pipe length in m. Finite and more than 0. C<diameter>: inside diameter in m. Finite and more than 0. C<roughness>: wall roughness in m. Finite and 0 or more. C<viscosity>: kinematic viscosity in m^2/s. Finite and more than 0. B<Returns:> A pair [h, dh/dq]: the head loss in m and its slope. B<Errors:> InvalidInput, NoConvergence, NoValue. InvalidInput reports inputs outside the domains above. NoConvergence reports a friction equation that does not converge. NoValue reports a nonfinite result. B<Example:> C<< my $r = darcy_weisbach_loss_cw(0.1, 500, 0.3, 1e-4, 1e-6); >>

=head2 darcy_weisbach_loss_cw_f32

Single precision form of L</darcy_weisbach_loss_cw>. B<Call:> C<darcy_weisbach_loss_cw_f32($q, $length, $diameter, $roughness, $viscosity)>. B<Inputs:> See L</darcy_weisbach_loss_cw>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</darcy_weisbach_loss_cw>. B<Example:> C<< my $r = darcy_weisbach_loss_cw_f32(0.1, 500, 0.3, 1e-4, 1e-6); >>

=head2 sparse_pcg_solve

Solves A x = b for a symmetric positive definite sparse matrix with Jacobi-preconditioned conjugate gradients. B<Call:> C<sparse_pcg_solve($row_ptr, $col, $val, $b, $x, $tol, $max_iter)>. B<Inputs:> C<row_ptr>: array reference of n + 1 row starts in CSR form, from 0, not decreasing. C<col>: array reference of column indices, each below n. C<val>: array reference of finite values with positive diagonals. C<b>: array reference of n finite values. C<x>: array reference of n finite start values; it holds the solution after a successful call. C<tol>: relative residual limit, finite and more than 0. C<max_iter>: most iterations, 1 or more. B<Returns:> The number of iterations done. B<Errors:> InvalidInput, NoConvergence. InvalidInput reports inputs outside the domains above. NoConvergence reports that the stop rule is not met. B<Example:> C<< my $it = sparse_pcg_solve([0,2,4],[0,1,0,1],[4,1,1,3],[1,2],my $x=[0,0],1e-12,10); >>

=head2 sparse_pcg_solve_f32

Single precision form of L</sparse_pcg_solve>. B<Call:> C<sparse_pcg_solve_f32($row_ptr, $col, $val, $b, $x, $tol, $max_iter)>. B<Inputs:> See L</sparse_pcg_solve>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</sparse_pcg_solve>. B<Example:> C<< my $it = sparse_pcg_solve_f32([0,2,4],[0,1,0,1],[4,1,1,3],[1,2],my $x=[0,0],1e-5,10); >>

=head2 inp_counts

Counts the nodes and pipes in the text of a network file. You need it to know how big your buffers must be before you read the file. B<Call:> C<inp_counts($text)>. B<Inputs:> C<text>: the file content as UTF-8 text. It is not a path. B<Returns:> A hash reference with the number of junctions, reservoirs, tanks and pipes. The keys are junctions, reservoirs, tanks and pipes. B<Errors:> Parse reports invalid input text. Counting does not validate numeric fields. B<Example:> C<< my $counts = inp_counts("[JUNCTIONS]\nJ1 10 0.5\n"); >>

=head2 inp_counts_f32

Single precision form of L</inp_counts>. B<Call:> C<inp_counts_f32($text)>. B<Inputs:> See L</inp_counts>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</inp_counts>. B<Example:> C<< my $counts = inp_counts_f32("[JUNCTIONS]\nJ1 10 0.5\n"); >>

=head2 inp_read

Reads a network from the text of a network file into your buffers. Use it to load a network that you made in another tool. B<Call:> C<inp_read($text, $tables)>. B<Inputs:> C<text>: the file content as UTF-8 text. C<tables>: buffers that you own, with the lengths that C<inp_counts> gave. Every number in the file must be finite in the number type. B<Returns:> A hash reference with units and headloss. The ids, junctions, reservoirs, tanks and pipes go into your buffers, with the flow unit and the loss formula of the file. The numbers are not converted. The default flow unit is gallons per minute. The keys are units and headloss. B<Errors:> Parse reports invalid input text. InvalidInput reports incorrect buffer lengths. B<Example:> C<< my $tables = { junction_ids => [undef], junctions => [{}], reservoir_ids => [], reservoirs => [], tank_ids => [], tanks => [], pipe_ids => [], pipes => [] }; my $opts = inp_read("[JUNCTIONS]\nJ1 10 0.5\n", $tables); >>

=head2 inp_read_f32

Single precision form of L</inp_read>. B<Call:> C<inp_read_f32($text, $tables)>. B<Inputs:> See L</inp_read>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</inp_read>. B<Example:> C<< my $tables = { junction_ids => [undef], junctions => [{}], reservoir_ids => [], reservoirs => [], tank_ids => [], tanks => [], pipe_ids => [], pipes => [] }; my $opts = inp_read_f32("[JUNCTIONS]\nJ1 10 0.5\n", $tables); >>

=head2 inp_pattern_read

Reads the multipliers of one pattern from the text of a network file. B<Call:> C<inp_pattern_read($text, $id, $capacity)>. B<Inputs:> C<text>: the file content as UTF-8 text. C<id>: the pattern id. C<capacity>: the largest number of multipliers you accept. B<Returns:> An array reference of the multipliers. An id that is not in the file gives an empty array. B<Errors:> InvalidInput reports a capacity that is too small. Parse reports a bad number. B<Example:> C<< my $m = inp_pattern_read("[PATTERNS]\nP1 1 2 3\n", 'P1', 8); >>

=head2 inp_pattern_read_f32

Single precision form of L</inp_pattern_read>. B<Call:> C<inp_pattern_read_f32(...)>. B<Inputs:> See L</inp_pattern_read>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</inp_pattern_read>. B<Example:> C<< my $m = inp_pattern_read_f32("[PATTERNS]\nP1 1 2 3\n", 'P1', 8); >>

=head2 inp_curve_read

Reads the points of one curve from the text of a network file. B<Call:> C<inp_curve_read($text, $id, $capacity)>. B<Inputs:> C<text>: the file content as UTF-8 text. C<id>: the curve id. C<capacity>: the largest number of points you accept. B<Returns:> An array reference of [x, y] pairs. An id that is not in the file gives an empty array. B<Errors:> InvalidInput reports a capacity that is too small. Parse reports a bad number. B<Example:> C<< my $c = inp_curve_read("[CURVES]\nC1 1 2\n", 'C1', 8); >>

=head2 inp_curve_read_f32

Single precision form of L</inp_curve_read>. B<Call:> C<inp_curve_read_f32(...)>. B<Inputs:> See L</inp_curve_read>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</inp_curve_read>. B<Example:> C<< my $c = inp_curve_read_f32("[CURVES]\nC1 1 2\n", 'C1', 8); >>

=head2 inp_pump_read

Reads one pump of the PUMPS section by position. B<Call:> C<inp_pump_read($text, $index)>. B<Inputs:> C<text>: the file content as UTF-8 text. C<index>: the position from 0. B<Returns:> A hash reference with id, node1, node2, curve, has_power, power and speed, or undef when no pump has that position. B<Errors:> Parse reports a bad line or number. B<Example:> C<< my $p = inp_pump_read("[PUMPS]\nPU1 A B HEAD C1\n", 0); >>

=head2 inp_pump_read_f32

Single precision form of L</inp_pump_read>. B<Call:> C<inp_pump_read_f32(...)>. B<Inputs:> See L</inp_pump_read>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</inp_pump_read>. B<Example:> C<< my $p = inp_pump_read_f32("[PUMPS]\nPU1 A B HEAD C1\n", 0); >>

=head2 inp_valve_read

Reads one valve of the VALVES section by position. B<Call:> C<inp_valve_read($text, $index)>. B<Inputs:> C<text>: the file content as UTF-8 text. C<index>: the position from 0. B<Returns:> A hash reference with id, node1, node2, diameter, kind, setting and minor_loss, or undef when no valve has that position. Kind codes 0 to 5 mean PRV, PSV, PBV, FCV, TCV and GPV. B<Errors:> Parse reports a bad line, kind or number. B<Example:> C<< my $v = inp_valve_read("[VALVES]\nV1 A B 300 PRV 20 0\n", 0); >>

=head2 inp_valve_read_f32

Single precision form of L</inp_valve_read>. B<Call:> C<inp_valve_read_f32(...)>. B<Inputs:> See L</inp_valve_read>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</inp_valve_read>. B<Example:> C<< my $v = inp_valve_read_f32("[VALVES]\nV1 A B 300 PRV 20 0\n", 0); >>

=head2 inp_times_read

Reads the TIMES section in seconds. B<Call:> C<inp_times_read($text)>. B<Inputs:> C<text>: the file content as UTF-8 text. B<Returns:> A hash reference with duration, hydraulic_step and pattern_step. The defaults are 0, 3600 and 3600. B<Errors:> Parse reports a bad time. B<Example:> C<< my $t = inp_times_read("[TIMES]\nDURATION 2:00\n"); >>

=head2 inp_times_read_f32

Single precision form of L</inp_times_read>. B<Call:> C<inp_times_read_f32(...)>. B<Inputs:> See L</inp_times_read>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</inp_times_read>. B<Example:> C<< my $t = inp_times_read_f32("[TIMES]\nDURATION 2:00\n"); >>

=head2 inp_length_factor

Gives the number of metres in one length unit of a file. B<Call:> C<inp_length_factor($units)>. B<Inputs:> C<units>: the flow unit code 0 through 9, as for C<flow_unit_factor>. B<Returns:> The factor: 0.3048 for US units, else 1. B<Errors:> A unit code outside 0 through 9 returns NaN. B<Example:> C<< printf "%.4f\n", inp_length_factor(1); >>

=head2 inp_length_factor_f32

Single precision form of L</inp_length_factor>. B<Call:> C<inp_length_factor_f32(...)>. B<Inputs:> See L</inp_length_factor>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</inp_length_factor>. B<Example:> C<< printf "%.4f\n", inp_length_factor_f32(1); >>

=head2 inp_diameter_factor

Gives the number of metres in one pipe diameter unit of a file. B<Call:> C<inp_diameter_factor($units)>. B<Inputs:> C<units>: the flow unit code 0 through 9, as for C<flow_unit_factor>. B<Returns:> The factor: 0.0254 for US units, else 0.001. B<Errors:> A unit code outside 0 through 9 returns NaN. B<Example:> C<< printf "%.4f\n", inp_diameter_factor(1); >>

=head2 inp_diameter_factor_f32

Single precision form of L</inp_diameter_factor>. B<Call:> C<inp_diameter_factor_f32(...)>. B<Inputs:> See L</inp_diameter_factor>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</inp_diameter_factor>. B<Example:> C<< printf "%.4f\n", inp_diameter_factor_f32(1); >>

=head2 flow_unit_factor

Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s. B<Call:> C<flow_unit_factor($units)>. B<Inputs:> C<units> is an integer. Codes 0 through 9 mean CFS, GPM, MGD, IMGD, AFD, LPS, LPM, MLD, CMH and CMD. C<units>: the flow unit that C<inp_read> returned (for example gallons per minute or litres per second). B<Returns:> The factor. Multiply a file flow by it to get m^3/s. B<Errors:> No native domain error. A unit code outside 0 through 9 returns NaN. B<Example:> C<< printf "factor=%.6f\n", flow_unit_factor(5); >>

=head2 flow_unit_factor_f32

Single precision form of L</flow_unit_factor>. B<Call:> C<flow_unit_factor_f32($units)>. B<Inputs:> See L</flow_unit_factor>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</flow_unit_factor>. B<Example:> C<< printf "factor=%.6f\n", flow_unit_factor_f32(5); >>

=head2 manning_loss

Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall. B<Call:> C<manning_loss($q, $length, $diameter, $n)>. B<Inputs:> C<q>: flow in m^3/s. Finite. C<length>: pipe length in m. Finite and more than 0. C<diameter>: inside diameter in m. Finite and more than 0. C<n>: Manning roughness in s/m^(1/3). Finite and more than 0. Do not give a Hazen-Williams C. B<Returns:> A pair [h, dh/dq]: the head loss in m and its slope. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = manning_loss(0.05, 100, 0.3, 0.013); >>

=head2 manning_loss_f32

Single precision form of L</manning_loss>. B<Call:> C<manning_loss_f32($q, $length, $diameter, $n)>. B<Inputs:> See L</manning_loss>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</manning_loss>. B<Example:> C<< my $r = manning_loss_f32(0.05, 100, 0.3, 0.013); >>

=head2 minor_loss

Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone. B<Call:> C<minor_loss($q, $diameter, $k)>. B<Inputs:> C<q>: flow in m^3/s. Finite. C<diameter>: inside diameter in m. Finite and more than 0. C<k>: loss coefficient of the fitting, no unit. Finite and 0 or more. It is not a length. B<Returns:> A pair [h, dh/dq]: the head loss in m and its slope. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = minor_loss(0.05, 0.3, 2.5); >>

=head2 minor_loss_f32

Single precision form of L</minor_loss>. B<Call:> C<minor_loss_f32($q, $diameter, $k)>. B<Inputs:> See L</minor_loss>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</minor_loss>. B<Example:> C<< my $r = minor_loss_f32(0.05, 0.3, 2.5); >>

=head2 pipe_loss

Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve. B<Call:> C<pipe_loss($law, $pipe, $q)>. B<Inputs:> C<law>: the law to use: Hazen-Williams, Darcy-Weisbach (with a viscosity in m^2/s, more than 0) or Chezy-Manning. C<pipe>: the pipe data. C<length>, C<diameter> and C<roughness> are finite and more than 0. C<minor_loss> is finite and 0 or more. The roughness is a C value, a wall roughness in m or a Manning n, as C<law> says. C<q>: flow in m^3/s. Finite. B<Returns:> A pair [h, dh/dq]: the head loss in m and its slope. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = pipe_loss($law, $pipe, 0.05); >>

=head2 pipe_loss_f32

Single precision form of L</pipe_loss>. B<Call:> C<pipe_loss_f32($law, $pipe, $q)>. B<Inputs:> See L</pipe_loss>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</pipe_loss>. B<Example:> C<< my $r = pipe_loss_f32($law, $pipe, 0.05); >>

=head2 pump_curve_one_point

Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work. B<Call:> C<pump_curve_one_point($flow, $head)>. B<Inputs:> C<flow>: design flow in m^3/s. Finite and more than 0. C<head>: design head in m. Finite and more than 0. B<Returns:> The curve [h0, r, c]: the head at no flow in m, a drop factor and an exponent (always 2). B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = pump_curve_one_point(0.02, 30); >>

=head2 pump_curve_one_point_f32

Single precision form of L</pump_curve_one_point>. B<Call:> C<pump_curve_one_point_f32($flow, $head)>. B<Inputs:> See L</pump_curve_one_point>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</pump_curve_one_point>. B<Example:> C<< my $r = pump_curve_one_point_f32(0.02, 30); >>

=head2 pump_curve_three_points

Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump. B<Call:> C<pump_curve_three_points($points)>. B<Inputs:> C<points>: three pairs C<[flow, head]>. Flow in m^3/s and head in m. All values are finite. The first flow is 0. The flows rise (0 < q1 < q2). The heads fall (h0 > h1 > h2 >= 0). B<Returns:> The curve [h0, r, c]: the head at no flow in m, a drop factor and an exponent. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = pump_curve_three_points([ [ 0, 40 ], [ 0.02, 30 ], [ 0.04, 12 ] ]); >>

=head2 pump_curve_three_points_f32

Single precision form of L</pump_curve_three_points>. B<Call:> C<pump_curve_three_points_f32($points)>. B<Inputs:> See L</pump_curve_three_points>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</pump_curve_three_points>. B<Example:> C<< my $r = pump_curve_three_points_f32([ [ 0, 40 ], [ 0.02, 30 ], [ 0.04, 12 ] ]); >>

=head2 pump_gain

Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network. B<Call:> C<pump_gain($curve, $speed, $q)>. B<Inputs:> C<curve>: C<[h0, r, c]> from a curve function. All values are finite. C<h0> is more than 0, C<r> is 0 or more and C<c> is more than 0. C<speed>: speed as a ratio of the full speed (1 is full speed), no unit. Finite and more than 0. Do not give rpm. C<q>: flow in m^3/s. Finite and 0 or more. B<Returns:> A pair [h, dh/dq]: the head gain in m and its slope (never above 0). B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result, including the slope at zero flow when c is below 1. B<Example:> C<< my $r = pump_gain([ 40, 25000, 2 ], 1, 0.02); >>

=head2 pump_gain_f32

Single precision form of L</pump_gain>. B<Call:> C<pump_gain_f32($curve, $speed, $q)>. B<Inputs:> See L</pump_gain>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</pump_gain>. B<Example:> C<< my $r = pump_gain_f32([ 40, 25000, 2 ], 1, 0.02); >>

=head2 pump_flow_at_head

Finds pump flow and its slope from a head. B<Call:> C<pump_flow_at_head($curve, $speed, $head)>. B<Inputs:> C<$curve> is C<[h0, r, c]>, all positive and finite. Speed must be positive and finite. Head in m must be finite and nonnegative. B<Returns:> An array reference C<[flow, derivative with respect to head]>. Flow is in m^3/s. B<Errors:> InvalidInput for a domain error; NoValue at or above the speed-adjusted shutoff head or for a nonfinite result. B<Example:> C<< my $r = pump_flow_at_head([40, 25000, 2], 1, 30); >>

=head2 pump_flow_at_head_f32

Single precision form of L</pump_flow_at_head>. B<Call:> C<pump_flow_at_head_f32($curve, $speed, $head)>. B<Inputs:> See L</pump_flow_at_head>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</pump_flow_at_head>. B<Example:> C<< my $r = pump_flow_at_head_f32([40, 25000, 2], 1, 30); >>

=head2 tank_area

Tells you the floor area of a round tank. You need it to turn a flow into a change of level. B<Call:> C<tank_area($tank)>. B<Inputs:> C<tank>: the tank data. Elevation and levels in m, all finite, with 0 <= min_level <= init_level <= max_level. Diameter in m, finite and more than 0. B<Returns:> The area in m^2. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $area = tank_area($tank); >>

=head2 tank_area_f32

Single precision form of L</tank_area>. B<Call:> C<tank_area_f32($tank)>. B<Inputs:> See L</tank_area>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</tank_area>. B<Example:> C<< my $area = tank_area_f32($tank); >>

=head2 tank_volume

Tells you how much water a round tank holds at a given level. B<Call:> C<tank_volume($tank, $level)>. B<Inputs:> C<tank>: the tank data, as for C<tank_area>. C<level>: water depth above the tank bottom in m. Finite and from C<min_level> to C<max_level>. B<Returns:> The volume in m^3. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $volume = tank_volume($tank, 3); >>

=head2 tank_volume_f32

Single precision form of L</tank_volume>. B<Call:> C<tank_volume_f32($tank, $level)>. B<Inputs:> See L</tank_volume>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</tank_volume>. B<Example:> C<< my $volume = tank_volume_f32($tank, 3); >>

=head2 tank_step

Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time. B<Call:> C<tank_step($tank, $level, $inflow, $dt)>. B<Inputs:> C<tank>: the tank data, as for C<tank_area>. C<level>: the present depth in m. Finite and from C<min_level> to C<max_level>. C<inflow>: net flow into the tank in m^3/s. Finite. A negative value means the tank drains. C<dt>: time step in s. Finite and more than 0. B<Returns:> The new level in m. It stays between min_level and max_level. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $level = tank_step($tank, 3, 0.01, 600); >>

=head2 tank_step_f32

Single precision form of L</tank_step>. B<Call:> C<tank_step_f32($tank, $level, $inflow, $dt)>. B<Inputs:> See L</tank_step>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</tank_step>. B<Example:> C<< my $level = tank_step_f32($tank, 3, 0.01, 600); >>

=head2 pattern_factor

Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night. B<Call:> C<pattern_factor($factors, $step, $time)>. B<Inputs:> C<factors>: the pattern, one or more values with no unit. Each value is finite and 0 or more. C<step>: the time that one value lasts, in s. Finite and more than 0. C<time>: the time in s. Finite and 0 or more. B<Returns:> The multiplier, no unit. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< printf "factor=%.6f\n", pattern_factor([ 0.8, 1.2, 1 ], 3600, 5000); >>

=head2 pattern_factor_f32

Single precision form of L</pattern_factor>. B<Call:> C<pattern_factor_f32($factors, $step, $time)>. B<Inputs:> See L</pattern_factor>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</pattern_factor>. B<Example:> C<< printf "factor=%.6f\n", pattern_factor_f32([ 0.8, 1.2, 1 ], 3600, 5000); >>

=head2 curve_tank_volume

Finds tank volume by linear interpolation. B<Call:> C<curve_tank_volume($curve, $level)>. B<Inputs:> Use the volume curve described above. Level in m must be finite and within the curve endpoints. B<Returns:> A Perl number: volume in m^3. B<Errors:> InvalidInput for a bad curve or level; NoValue for a nonfinite result. B<Example:> C<< my $v = curve_tank_volume([[0, 0], [2, 100], [4, 250]], 3); >>

=head2 curve_tank_volume_f32

Single precision form of L</curve_tank_volume>. B<Call:> C<curve_tank_volume_f32($curve, $level)>. B<Inputs:> See L</curve_tank_volume>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</curve_tank_volume>. B<Example:> C<< my $v = curve_tank_volume_f32([[0, 0], [2, 100], [4, 250]], 3); >>

=head2 curve_tank_level

Finds tank level by inverse linear interpolation. B<Call:> C<curve_tank_level($curve, $volume)>. B<Inputs:> Use the volume curve described above. Volume in m^3 must be finite and within the curve endpoints. B<Returns:> A Perl number: level in m. B<Errors:> InvalidInput for a bad curve or volume; NoValue for a nonfinite result. B<Example:> C<< my $h = curve_tank_level([[0, 0], [2, 100], [4, 250]], 100); >>

=head2 curve_tank_level_f32

Single precision form of L</curve_tank_level>. B<Call:> C<curve_tank_level_f32($curve, $volume)>. B<Inputs:> See L</curve_tank_level>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</curve_tank_level>. B<Example:> C<< my $h = curve_tank_level_f32([[0, 0], [2, 100], [4, 250]], 100); >>

=head2 tank_fill_time

Finds the time until a cylindrical tank reaches a level limit. B<Call:> C<tank_fill_time($tank, $level, $inflow)>. B<Inputs:> Use the tank record described above. Level must be finite and within its limits. Inflow in m^3/s must be finite. Negative inflow drains the tank. B<Returns:> A Perl number: time in s to the limit in the direction of flow. B<Errors:> InvalidInput for a bad tank, level or inflow; NoValue for zero inflow or a nonfinite result. B<Example:> C<< my $seconds = tank_fill_time($tank, 3, 0.01); >>

=head2 tank_fill_time_f32

Single precision form of L</tank_fill_time>. B<Call:> C<tank_fill_time_f32($tank, $level, $inflow)>. B<Inputs:> See L</tank_fill_time>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</tank_fill_time>. B<Example:> C<< my $seconds = tank_fill_time_f32($tank, 3, 0.01); >>

=head2 curve_tank_fill_time

Finds the time until a curve tank reaches its upper or lower limit. B<Call:> C<curve_tank_fill_time($curve, $level, $inflow)>. B<Inputs:> Use the volume curve described above. Level must be within the curve. Inflow in m^3/s must be finite. Negative inflow drains the tank. B<Returns:> A Perl number: time in s to the endpoint in the direction of flow. B<Errors:> InvalidInput for a bad curve, level or inflow; NoValue for zero inflow or a nonfinite result. B<Example:> C<< my $t = curve_tank_fill_time([[0, 0], [2, 100], [4, 250]], 3, 0.5); >>

=head2 curve_tank_fill_time_f32

Single precision form of L</curve_tank_fill_time>. B<Call:> C<curve_tank_fill_time_f32($curve, $level, $inflow)>. B<Inputs:> See L</curve_tank_fill_time>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</curve_tank_fill_time>. B<Example:> C<< my $t = curve_tank_fill_time_f32([[0, 0], [2, 100], [4, 250]], 3, 0.5); >>

=head2 curve_tank_step

Finds the tank level after one step with a volume curve. B<Call:> C<curve_tank_step($curve, $level, $inflow, $dt)>. B<Inputs:> Use the volume curve described above. Level must be within the curve. Inflow in m^3/s must be finite. Time step in s must be positive and finite. B<Returns:> A Perl number: level in m, clamped to the curve endpoints. B<Errors:> InvalidInput for a bad curve, level, inflow or time step; NoValue for a nonfinite result. B<Example:> C<< my $h = curve_tank_step([[0, 0], [2, 100], [4, 250]], 3, 0.5, 60); >>

=head2 curve_tank_step_f32

Single precision form of L</curve_tank_step>. B<Call:> C<curve_tank_step_f32($curve, $level, $inflow, $dt)>. B<Inputs:> See L</curve_tank_step>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</curve_tank_step>. B<Example:> C<< my $h = curve_tank_step_f32([[0, 0], [2, 100], [4, 250]], 3, 0.5, 60); >>

=head2 eps_run

Runs a network through time and gives the heads, flows and tank levels at each step. Use it to see a day of changing demand and of tank filling. B<Call:> C<eps_run($model, $options, $buffers, $results)>. B<Inputs:> C<model> is a hash reference with junctions, reservoirs, tanks, pipes, law, pattern, pattern_step, hydraulic_step and steps. Reservoirs have head. Buffers hold a work array of at least work_len(junction_count, pipe_count) values. Results hold preallocated heads, flows and levels arrays. Heads and flows have steps * junction_count and steps * pipe_count values. Levels have (steps + 1) * tank_count values. Options follow the record rules above. Pattern factors must be finite and nonnegative. The pattern is nonempty. Times in s, levels and heads in m, flows in m^3/s. C<hydraulic_step>: length of one step in s. Finite and more than 0. C<pattern_step>: length of one pattern value in s. Finite and more than 0. C<steps>: number of steps. 1 or more. The pattern is not empty and has values of 0 or more. C<options>: as for C<gga_solve>. B<Returns:> Undef. The heads, flows and tank levels for every step are written to your arrays. B<Errors:> InvalidInput, Singular, NoConvergence, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. Singular reports a disconnected junction or failed pivot. NoConvergence reports the iteration limit. B<Example:> C<< my $model = { junctions => $net->{junctions}, reservoirs => $net->{fixed}, tanks => [], pipes => [$pipe], law => $law, pattern => [1, 1.5], pattern_step => 3600, hydraulic_step => 3600, steps => 2 }; my $results = { heads => [0, 0], flows => [0, 0], levels => [] }; eps_run($model, $options, {work => $work}, $results); >>

=head2 eps_run_f32

Single precision form of L</eps_run>. B<Call:> C<eps_run_f32($model, $options, $buffers, $results)>. B<Inputs:> See L</eps_run>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</eps_run>. B<Example:> C<< my $model = { junctions => $net->{junctions}, reservoirs => $net->{fixed}, tanks => [], pipes => [$pipe], law => $law, pattern => [1, 1.5], pattern_step => 3600, hydraulic_step => 3600, steps => 2 }; my $results = { heads => [0, 0], flows => [0, 0], levels => [] }; eps_run_f32($model, { %{$options}, tolerance => 1e-3 }, {work => $work}, $results); >>


=head2 controls_apply_time

Checks the simple controls and the rules of a set of links and changes their open state and settings. B<Call:> C<controls_apply_time($elevations, $fixed, $simple, $rules, 5, 1, 10, $links)>. B<Inputs:> The first four are number lists. C<previous> is the earlier time, used when C<has_previous> is 1. C<links> is a list of open, setting pairs and changes only on success. Records are flat lists of numbers. See docs/expansion/x30-pumps-and-valves-in-the-solv.md, section Flat encoding of controls. B<Returns:> The changed flag, 0 or 1. B<Errors:> InvalidInput, NoValue. B<Example:> C<< my ($elevations, $fixed, $simple, $rules, $links, $next) = ([0], [50], [0, 1, 0, 0, 0, 0, 30, 1, 2, 5, 2, 0, 0, 10], [1, 3, 1, 1, 0, 0, 3, 0, 1, 0, 1, 1, 0], [1, 1, 1, 2], [0, 0, 0, 0]); my $changed = controls_apply_time($elevations, $fixed, $simple, $rules, 5, 1, 10, $links); >>

=head2 controls_apply_time_f32

Single precision form of L</controls_apply_time>. B<Call:> C<controls_apply_time_f32(...)>. B<Inputs:> See L</controls_apply_time>; floating inputs round to float32. B<Returns:> The same type. B<Errors:> See L</controls_apply_time>. B<Example:> C<< my ($elevations, $fixed, $simple, $rules, $links, $next) = ([0], [50], [0, 1, 0, 0, 0, 0, 30, 1, 2, 5, 2, 0, 0, 10], [1, 3, 1, 1, 0, 0, 3, 0, 1, 0, 1, 1, 0], [1, 1, 1, 2], [0, 0, 0, 0]); my $changed = controls_apply_time_f32($elevations, $fixed, $simple, $rules, 5, 1, 10, $links); >>

=head2 controls_apply_pressure

Checks the simple controls and the rules of a set of links and changes their open state and settings. B<Call:> C<controls_apply_pressure($elevations, $fixed, $simple, $rules, [40], $links)>. B<Inputs:> The first four are number lists. C<heads> are the junction heads in m. C<links> changes only on success. Records are flat lists of numbers. See docs/expansion/x30-pumps-and-valves-in-the-solv.md, section Flat encoding of controls. B<Returns:> The changed flag, 0 or 1. B<Errors:> InvalidInput, NoValue. B<Example:> C<< my ($elevations, $fixed, $simple, $rules, $links, $next) = ([0], [50], [0, 1, 0, 0, 0, 0, 30, 1, 2, 5, 2, 0, 0, 10], [1, 3, 1, 1, 0, 0, 3, 0, 1, 0, 1, 1, 0], [1, 1, 1, 2], [0, 0, 0, 0]); my $changed = controls_apply_pressure($elevations, $fixed, $simple, $rules, [40], $links); >>

=head2 controls_apply_pressure_f32

Single precision form of L</controls_apply_pressure>. B<Call:> C<controls_apply_pressure_f32(...)>. B<Inputs:> See L</controls_apply_pressure>; floating inputs round to float32. B<Returns:> The same type. B<Errors:> See L</controls_apply_pressure>. B<Example:> C<< my ($elevations, $fixed, $simple, $rules, $links, $next) = ([0], [50], [0, 1, 0, 0, 0, 0, 30, 1, 2, 5, 2, 0, 0, 10], [1, 3, 1, 1, 0, 0, 3, 0, 1, 0, 1, 1, 0], [1, 1, 1, 2], [0, 0, 0, 0]); my $changed = controls_apply_pressure_f32($elevations, $fixed, $simple, $rules, [40], $links); >>

=head2 controls_apply_rules

Checks the simple controls and the rules of a set of links and changes their open state and settings. B<Call:> C<controls_apply_rules($elevations, $fixed, $simple, $rules, [40], 10, $links, $next)>. B<Inputs:> The first four are number lists. C<heads> are the junction heads in m. C<links> is read. C<next> receives the new pairs only on success. Records are flat lists of numbers. See docs/expansion/x30-pumps-and-valves-in-the-solv.md, section Flat encoding of controls. B<Returns:> The changed flag, 0 or 1. B<Errors:> InvalidInput, NoValue. B<Example:> C<< my ($elevations, $fixed, $simple, $rules, $links, $next) = ([0], [50], [0, 1, 0, 0, 0, 0, 30, 1, 2, 5, 2, 0, 0, 10], [1, 3, 1, 1, 0, 0, 3, 0, 1, 0, 1, 1, 0], [1, 1, 1, 2], [0, 0, 0, 0]); my $changed = controls_apply_rules($elevations, $fixed, $simple, $rules, [40], 10, $links, $next); >>

=head2 controls_apply_rules_f32

Single precision form of L</controls_apply_rules>. B<Call:> C<controls_apply_rules_f32(...)>. B<Inputs:> See L</controls_apply_rules>; floating inputs round to float32. B<Returns:> The same type. B<Errors:> See L</controls_apply_rules>. B<Example:> C<< my ($elevations, $fixed, $simple, $rules, $links, $next) = ([0], [50], [0, 1, 0, 0, 0, 0, 30, 1, 2, 5, 2, 0, 0, 10], [1, 3, 1, 1, 0, 0, 3, 0, 1, 0, 1, 1, 0], [1, 1, 1, 2], [0, 0, 0, 0]); my $changed = controls_apply_rules_f32($elevations, $fixed, $simple, $rules, [40], 10, $links, $next); >>

=head2 bulk_decay

Gives the concentration after a first-order decay in the bulk water, in mg/L. B<Call:> C<bulk_decay($c0, $k, $time)>. B<Inputs:> C<c0>: start concentration in mg/L. Finite and 0 or more. C<k>: decay rate in 1/s. Finite. C<time>: time in s. Finite and 0 or more. Each number input also takes C<{ value =E<gt> ..., std_dev =E<gt> ... }>; the result is then a hash with C<value>, C<std_dev> and C<gradient>. B<Returns:> The concentration in mg/L. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = bulk_decay(8, 0.2, 3); >>

=head2 bulk_decay_f32

Single precision form of L</bulk_decay>. B<Call:> C<bulk_decay_f32($c0, $k, $time)>. B<Inputs:> See L</bulk_decay>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</bulk_decay>. B<Example:> C<< my $r = bulk_decay_f32(8, 0.2, 3); >>

=head2 wall_rate_first_order

Gives the first-order wall reaction rate with mass transfer, in 1/s. B<Call:> C<wall_rate_first_order($kw, $kf, $radius)>. B<Inputs:> C<kw>: wall rate constant in m/s. C<kf>: mass transfer constant in m/s. Both finite and more than 0 together. C<radius>: pipe radius in m. Finite and more than 0. Each number input also takes C<{ value =E<gt> ..., std_dev =E<gt> ... }>; the result is then a hash with C<value>, C<std_dev> and C<gradient>. B<Returns:> The rate in 1/s. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = wall_rate_first_order(2e-6, 2e-6, 0.05); >>

=head2 wall_rate_first_order_f32

Single precision form of L</wall_rate_first_order>. B<Call:> C<wall_rate_first_order_f32($kw, $kf, $radius)>. B<Inputs:> See L</wall_rate_first_order>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</wall_rate_first_order>. B<Example:> C<< my $r = wall_rate_first_order_f32(2e-6, 2e-6, 0.05); >>

=head2 node_mix

Gives the flow-weighted concentration at a node. B<Call:> C<node_mix($flows, $concs)>. B<Inputs:> C<flows>: array ref of inflows in m^3/s. C<concs>: array ref of concentrations in mg/L. Both have the same length. The flows must not all be 0. B<Returns:> The mixed concentration in mg/L. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = node_mix([ 1, 3 ], [ 10, 20 ]); >>

=head2 node_mix_f32

Single precision form of L</node_mix>. B<Call:> C<node_mix_f32($flows, $concs)>. B<Inputs:> See L</node_mix>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</node_mix>. B<Example:> C<< my $r = node_mix_f32([ 1, 3 ], [ 10, 20 ]); >>

=head2 pipe_travel_time

Gives the time that water needs to pass along a pipe, in s. B<Call:> C<pipe_travel_time($length, $diameter, $flow)>. B<Inputs:> C<length>: pipe length in m. C<diameter>: pipe diameter in m. C<flow>: flow in m^3/s. All finite and more than 0. Each number input also takes C<{ value =E<gt> ..., std_dev =E<gt> ... }>; the result is then a hash with C<value>, C<std_dev> and C<gradient>. B<Returns:> The travel time in s. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = pipe_travel_time(200, 0.5, 0.05); >>

=head2 pipe_travel_time_f32

Single precision form of L</pipe_travel_time>. B<Call:> C<pipe_travel_time_f32($length, $diameter, $flow)>. B<Inputs:> See L</pipe_travel_time>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</pipe_travel_time>. B<Example:> C<< my $r = pipe_travel_time_f32(200, 0.5, 0.05); >>

=head2 pipe_step_outlet_lag

Gives the concentration at a pipe outlet after a step change at the inlet, with the LAG method. B<Call:> C<pipe_step_outlet_lag($c_old, $c_new, $k, $travel_time, $time)>. B<Inputs:> C<c_old>, C<c_new>: concentrations in mg/L, 0 or more. C<k>: decay rate in 1/s. C<travel_time>: travel time in s, more than 0. C<time>: time in s, 0 or more. Each number input also takes C<{ value =E<gt> ..., std_dev =E<gt> ... }>; the result is then a hash with C<value>, C<std_dev> and C<gradient>. B<Returns:> The outlet concentration in mg/L. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = pipe_step_outlet_lag(0, 4, 0.001, 100, 200); >>

=head2 pipe_step_outlet_lag_f32

Single precision form of L</pipe_step_outlet_lag>. B<Call:> C<pipe_step_outlet_lag_f32($c_old, $c_new, $k, $travel_time, $time)>. B<Inputs:> See L</pipe_step_outlet_lag>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</pipe_step_outlet_lag>. B<Example:> C<< my $r = pipe_step_outlet_lag_f32(0, 4, 0.001, 100, 200); >>

=head2 tank_cmix_step

Gives the concentration in a complete-mix tank after one step. B<Call:> C<tank_cmix_step($volume, $conc, $c_in, $inflow, $outflow, $dt)>. B<Inputs:> C<volume>: start volume in m^3, more than 0. C<conc>: tank concentration in mg/L. C<c_in>: inflow concentration in mg/L. C<inflow>, C<outflow>: flows in m^3/s, 0 or more. C<dt>: step in s, more than 0. Each number input also takes C<{ value =E<gt> ..., std_dev =E<gt> ... }>; the result is then a hash with C<value>, C<std_dev> and C<gradient>. B<Returns:> The new concentration in mg/L. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = tank_cmix_step(50, 2, 10, 0.5, 0.5, 100); >>

=head2 tank_cmix_step_f32

Single precision form of L</tank_cmix_step>. B<Call:> C<tank_cmix_step_f32($volume, $conc, $c_in, $inflow, $outflow, $dt)>. B<Inputs:> See L</tank_cmix_step>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</tank_cmix_step>. B<Example:> C<< my $r = tank_cmix_step_f32(50, 2, 10, 0.5, 0.5, 100); >>

=head2 tank_fifo_outflow

Gives the concentration of the water that leaves a FIFO tank. B<Call:> C<tank_fifo_outflow($volumes, $concs, $out_volume)>. B<Inputs:> C<volumes>: array ref of segment volumes in m^3, oldest first. C<concs>: array ref of concentrations in mg/L, same length. C<out_volume>: volume that leaves, in m^3. B<Returns:> The outflow concentration in mg/L. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = tank_fifo_outflow([ 10, 10 ], [ 1, 3 ], 15); >>

=head2 tank_fifo_outflow_f32

Single precision form of L</tank_fifo_outflow>. B<Call:> C<tank_fifo_outflow_f32($volumes, $concs, $out_volume)>. B<Inputs:> See L</tank_fifo_outflow>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</tank_fifo_outflow>. B<Example:> C<< my $r = tank_fifo_outflow_f32([ 10, 10 ], [ 1, 3 ], 15); >>

=head2 tank_lifo_outflow

Gives the concentration of the water that leaves a LIFO tank. B<Call:> C<tank_lifo_outflow($volumes, $concs, $out_volume)>. B<Inputs:> C<volumes>: array ref of segment volumes in m^3, oldest first. C<concs>: array ref of concentrations in mg/L, same length. C<out_volume>: volume that leaves, in m^3. B<Returns:> The outflow concentration in mg/L. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = tank_lifo_outflow([ 10, 10 ], [ 1, 3 ], 15); >>

=head2 tank_lifo_outflow_f32

Single precision form of L</tank_lifo_outflow>. B<Call:> C<tank_lifo_outflow_f32($volumes, $concs, $out_volume)>. B<Inputs:> See L</tank_lifo_outflow>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</tank_lifo_outflow>. B<Example:> C<< my $r = tank_lifo_outflow_f32([ 10, 10 ], [ 1, 3 ], 15); >>

=head2 tank_event_time_lin

Gives the time in a step at which a round tank reaches a level. B<Call:> C<tank_event_time_lin($tank, $level, $target, $inflow)>. B<Inputs:> C<tank>: the tank data, as for C<tank_area>. C<level>: present level in m. C<target>: level to reach in m. C<inflow>: net flow in m^3/s. B<Returns:> The time in s, or undef when the tank does not reach the level. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = tank_event_time_lin($tank, 2, 4, 0.01); >>

=head2 tank_event_time_lin_f32

Single precision form of L</tank_event_time_lin>. B<Call:> C<tank_event_time_lin_f32($tank, $level, $target, $inflow)>. B<Inputs:> See L</tank_event_time_lin>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</tank_event_time_lin>. B<Example:> C<< my $r = tank_event_time_lin_f32($tank, 2, 4, 0.01); >>

=head2 eps_run_curve_euler

Runs a network through time like L</eps_run>, but each tank can have a table of level and volume. The level moves with the explicit Euler level step. B<Call:> C<eps_run_curve_euler($model, $curves, $options, $buffers, $results)>. B<Inputs:> C<model>, C<options>, C<buffers> and C<results>: as for L</eps_run>. C<curves>: an array reference with one entry for each tank. Each entry is an array reference of C<[level, volume]> pairs; an empty entry gives a round tank. B<Returns:> Undef. The heads, flows and tank levels for every step are written to your arrays. B<Errors:> InvalidInput when C<curves> is not valid, or an error of L</eps_run>. B<Example:> C<< my $p = { %{$pipe}, length => 400, diameter => 0.3, roughness => 120 }; my $model = { junctions => [{ elevation => 0, demand => 0 }], reservoirs => [{ head => 60 }], tanks => [{ elevation => 40, init_level => 2, min_level => 0, max_level => 6, diameter => 3 }], pipes => [$p, { %{$p}, start => 0, end => 2 }], law => { kind => 0, viscosity => 1e-6 }, pattern => [1], pattern_step => 60, hydraulic_step => 60, steps => 1 }; my $results = { heads => [0], flows => [0, 0], levels => [0, 0] }; eps_run_curve_euler($model, [ [ [0, 0], [6, 42] ] ], { tolerance => 1e-8, max_iterations => 100 }, {work => [(0) x 32]}, $results); >>

=head2 eps_run_curve_euler_f32

Single precision form of L</eps_run_curve_euler>. B<Call:> C<eps_run_curve_euler_f32($model, $curves, $options, $buffers, $results)>. B<Inputs:> See L</eps_run_curve_euler>; floating inputs round to float32. B<Returns:> Undef. B<Errors:> As for L</eps_run_curve_euler>. B<Example:> C<< my $p = { %{$pipe}, length => 400, diameter => 0.3, roughness => 120 }; my $model = { junctions => [{ elevation => 0, demand => 0 }], reservoirs => [{ head => 60 }], tanks => [{ elevation => 40, init_level => 2, min_level => 0, max_level => 6, diameter => 3 }], pipes => [$p, { %{$p}, start => 0, end => 2 }], law => { kind => 0, viscosity => 1e-6 }, pattern => [1], pattern_step => 60, hydraulic_step => 60, steps => 1 }; my $results = { heads => [0], flows => [0, 0], levels => [0, 0] }; eps_run_curve_euler_f32($model, [ [ [0, 0], [6, 42] ] ], { tolerance => 1e-3, max_iterations => 100 }, {work => [(0) x 32]}, $results); >>

=head2 eps_run_curve_trap

Runs a network through time like L</eps_run>, but each tank can have a table of level and volume. The level moves with the trapezoidal level step, which solves the network twice in each step. B<Call:> C<eps_run_curve_trap($model, $curves, $options, $buffers, $results)>. B<Inputs:> C<model>, C<options>, C<buffers> and C<results>: as for L</eps_run>. C<curves>: an array reference with one entry for each tank. Each entry is an array reference of C<[level, volume]> pairs; an empty entry gives a round tank. B<Returns:> Undef. The heads, flows and tank levels for every step are written to your arrays. B<Errors:> InvalidInput when C<curves> is not valid, or an error of L</eps_run>. B<Example:> C<< my $p = { %{$pipe}, length => 400, diameter => 0.3, roughness => 120 }; my $model = { junctions => [{ elevation => 0, demand => 0 }], reservoirs => [{ head => 60 }], tanks => [{ elevation => 40, init_level => 2, min_level => 0, max_level => 6, diameter => 3 }], pipes => [$p, { %{$p}, start => 0, end => 2 }], law => { kind => 0, viscosity => 1e-6 }, pattern => [1], pattern_step => 60, hydraulic_step => 60, steps => 1 }; my $results = { heads => [0], flows => [0, 0], levels => [0, 0] }; eps_run_curve_trap($model, [ [ [0, 0], [6, 42] ] ], { tolerance => 1e-8, max_iterations => 100 }, {work => [(0) x 32]}, $results); >>

=head2 eps_run_curve_trap_f32

Single precision form of L</eps_run_curve_trap>. B<Call:> C<eps_run_curve_trap_f32($model, $curves, $options, $buffers, $results)>. B<Inputs:> See L</eps_run_curve_trap>; floating inputs round to float32. B<Returns:> Undef. B<Errors:> As for L</eps_run_curve_trap>. B<Example:> C<< my $p = { %{$pipe}, length => 400, diameter => 0.3, roughness => 120 }; my $model = { junctions => [{ elevation => 0, demand => 0 }], reservoirs => [{ head => 60 }], tanks => [{ elevation => 40, init_level => 2, min_level => 0, max_level => 6, diameter => 3 }], pipes => [$p, { %{$p}, start => 0, end => 2 }], law => { kind => 0, viscosity => 1e-6 }, pattern => [1], pattern_step => 60, hydraulic_step => 60, steps => 1 }; my $results = { heads => [0], flows => [0, 0], levels => [0, 0] }; eps_run_curve_trap_f32($model, [ [ [0, 0], [6, 42] ] ], { tolerance => 1e-3, max_iterations => 100 }, {work => [(0) x 32]}, $results); >>

=head2 curve_tank_event_time_lin

Gives the time in a step at which a tank with a level-volume curve reaches a level. B<Call:> C<curve_tank_event_time_lin($curve, $level, $target, $inflow)>. B<Inputs:> C<curve>: array ref of [level, volume] pairs. C<level>: present level in m. C<target>: level to reach in m. C<inflow>: net flow in m^3/s. B<Returns:> The time in s, or undef when the tank does not reach the level. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = curve_tank_event_time_lin([ [ 0, 0 ], [ 1, 2 ], [ 2, 8 ], [ 4, 32 ] ], 1, 2, 3); >>

=head2 curve_tank_event_time_lin_f32

Single precision form of L</curve_tank_event_time_lin>. B<Call:> C<curve_tank_event_time_lin_f32($curve, $level, $target, $inflow)>. B<Inputs:> See L</curve_tank_event_time_lin>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</curve_tank_event_time_lin>. B<Example:> C<< my $r = curve_tank_event_time_lin_f32([ [ 0, 0 ], [ 1, 2 ], [ 2, 8 ], [ 4, 32 ] ], 1, 2, 3); >>

=head2 event_step

Gives a step that ends at an event. B<Call:> C<event_step($dt, $event, $has_event)>. B<Inputs:> C<dt>: step in s, more than 0. C<event>: time to the event in s. C<has_event>: 1 when the event exists, else 0. Then C<event> is ignored. B<Returns:> The shortened step in s. B<Errors:> InvalidInput, NoValue. InvalidInput reports inputs outside the domains above. NoValue reports a nonfinite result. B<Example:> C<< my $r = event_step(10, 4, 1); >>

=head2 event_step_f32

Single precision form of L</event_step>. B<Call:> C<event_step_f32($dt, $event, $has_event)>. B<Inputs:> See L</event_step>; floating inputs round to float32. B<Returns:> The same type; floating results use float32. B<Errors:> See L</event_step>. B<Example:> C<< my $r = event_step_f32(10, 4, 1); >>

=head1 ERRORS

Native failure throws a subclass of L<Math::RiceMath::FluidNetwork::Error>. The full class prefix is C<Math::RiceMath::FluidNetwork::Error::>.

C<InvalidInput>: An argument is outside its domain, or a buffer has the wrong length. C<Singular>: A junction has no open path to a fixed head, or a matrix pivot fails. C<NoConvergence>: An iterative calculation reaches its iteration limit. C<NoValue>: A result is not finite in the selected precision, or a fill time has zero inflow. The inverse pump call also uses this error at or above shutoff. C<Parse>: Input text has a format error. C<index> identifies the input line when set. C<NullPointer>: A required native pointer is null. Normal Perl calls supply native buffers. C<Panic>: The native boundary caught a Rust panic. C<UnknownError>: The native error kind is unknown. C<LibraryNotFound>: Discovery did not find the native library. String conversion gives the searched location, expected filenames, fallback and prebuilt archive URL. This discovery exception has a message rather than native detail fields. C<OK>: This class exists for the native success kind. Successful public calls do not throw it.

Native exceptions expose C<status>, C<kind>, C<kind_name>, C<field>, C<reason> and C<position> methods. C<position> is the zero-based argument position when encoded in the status. It is otherwise undef. C<field> and C<reason> describe the failed input. C<expected>, C<found>, C<index>, C<expected_value> and C<found_value> methods return values only when the native detail set bit is present. Otherwise they return undef. String conversion returns the message. The error object stores these values under the same hash keys. C<Error-E<gt>throw($status, $detail)> constructs and throws the native subclass. Each call has its own detail. No stored global error state is used.

A callback must return an array reference C<[loss, derivative]>. A callback exception is caught at the FFI boundary and rethrown unchanged after C returns. Catch errors with C<eval { reynolds(0.05, 0, 1e-6); 1 }> and inspect C<$@>.

=head1 NUMBER TYPES AND ACCURACY

A Perl number goes to float64 in a call without a suffix. A C<_f32> call rounds inputs to float32. Results return as Perl numbers. Domain checks apply after conversion to the selected precision. Functions that report NoValue reject nonfinite numeric results as described in their entries. C<flow_unit_factor> can return NaN for an unknown unit code. Pairs and triples are array references. Records are hash references. Counts, indices, unit codes and C<max_iterations> are integers. Counts must fit the native integer type. Keep work sizes small enough to avoid overflow. Input file content is a string, not a path. It is encoded as UTF-8. Parsed IDs are copied strings. The reader does not convert file values to SI. C<flow_unit_factor> gives the multiplier for file flows. The binding has no hydraulic formulas. Results are the Rust results for float64 and float32. The repository report compares 1432 rows for each precision with independent calculations. Each row has its own error bound. All rows meet it. The reported C<worst> measures error in units of the rounding step times the scale of the values. The largest reported value is 2279.000 for C<gga_solve> in float64. These comparisons do not prove accuracy for every real network.

=head1 SEE ALSO

L<Math::RiceMath::FluidNetwork::Error>, L<Math::RiceMath::FluidNetwork::FFI> (internal adapter), L<Math::RiceMath>, L<https://github.com/ricemath/ricemath-fluid-network/blob/HEAD/docs/perl.md>, L<https://ricemath.com/>.

=head1 SUPPORT

Report faults or ask questions at L<https://github.com/ricemath/ricemath-fluid-network/issues>. See the module page at L<https://metacpan.org/pod/Math::RiceMath::FluidNetwork>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option. See the distribution LICENSE. L<https://justanyone.com> is the home page of Kevin J. Rice.

=cut
