package Math::RiceMath::FluidNetwork::FFI;
#<<<
use strict; use warnings; use File::Basename qw(dirname); use File::Spec (); use Encode qw(encode); use Carp qw(carp croak); use Scalar::Util qw(blessed looks_like_number); use Math::RiceMath::FluidNetwork::Error (); my ( $ffi, %layout );
my %MEASURED = map { $_ => 1 } qw(emitter_flow pressure_demand reynolds darcy_friction_factor darcy_weisbach_loss colebrook_friction_factor churchill_friction_factor
    haaland_friction_factor hazen_williams_resistance hazen_williams_loss hazen_williams_loss_rhw darcy_weisbach_loss_cw manning_loss minor_loss pump_curve_one_point
    bulk_decay wall_rate_first_order pipe_travel_time pipe_step_outlet_lag tank_cmix_step);
sub record_class {
    my ( $name, @fields ) = @_; my $class = __PACKAGE__ . '::' . $name;
    if (@fields) {
        $layout{$name} = [ map { $fields[ 2 * $_ + 1 ] } 0 .. @fields / 2 - 1 ];
        ## no critic (BuiltinFunctions::ProhibitStringyEval) -- Record layout uses the caller package.
        eval "package $class; FFI::Platypus::Record::record_layout_1(\@fields); 1;" or croak $@;
    }
    return $class;
}
sub loader {
    return $ffi if $ffi;
    my $path = Math::RiceMath::FluidNetwork::library_path();
    require FFI::Platypus;
    require FFI::Platypus::Record;
    require FFI::Platypus::Buffer;
    require FFI::Platypus::Memory;
    $ffi = FFI::Platypus->new( api => 2 ); $ffi->lib($path); record_class( 'Slice', opaque => 'data', size_t => 'len' );
    record_class( 'Detail', sint32 => 'code', uint32 => 'set', uint64 => 'expected', uint64 => 'found',
        uint64 => 'index', double => 'expected_value', double => 'found_value',
        'string(32)' => 'field', 'string(128)' => 'reason' ); record_class( 'Counts', map { ( size_t => $_ ) } qw(junctions reservoirs tanks pipes) );
    record_class( 'Parsed', sint32 => 'units', sint32 => 'headloss' ); record_class( 'Text', opaque => 'data', size_t => 'len' );
    for my $type (qw(double float)) {
        record_class( "Junction$type", $type => 'elevation', $type => 'demand' ); record_class( "Fixed$type", $type => 'head' );
        record_class( "Tank$type", map { ( $type => $_ ) } qw(elevation init_level min_level max_level diameter) ); record_class( "Pipe$type", size_t => 'start', size_t => 'end',
            ( map { ( $type => $_ ) } qw(length diameter roughness minor_loss) ), sint32 => 'open', ( $ffi->sizeof('size_t') == 8 ? ( uint32 => '_pad' ) : () ) );
        record_class( "InpTimes$type", map { ( $type => $_ ) } qw(duration hydraulic_step pattern_step) );
        record_class( "InpPump$type", sint32 => 'found', ( map { ( opaque => "${_}_data", size_t => "${_}_len" ) } qw(id node1 node2 curve) ), sint32 => 'has_power', $type => 'power', $type => 'speed', ( $type eq 'float' ? ( uint32 => '_pad' ) : () ) );
        record_class( "InpValve$type", sint32 => 'found', ( map { ( opaque => "${_}_data", size_t => "${_}_len" ) } qw(id node1 node2) ), $type => 'diameter', sint32 => 'kind', $type => 'setting', $type => 'minor_loss' );
        record_class( "Options$type", $type => 'tolerance', size_t => 'max_iterations' ); record_class( "Law$type", sint32 => 'kind', $type => 'viscosity' );
        record_class( "EpsModel$type", ( map { ( opaque => $_, size_t => "${_}_len" ) } qw(junctions reservoirs tanks pipes) ), sint32 => 'law_kind', $type => 'law_viscosity',
            opaque => 'pattern', size_t => 'pattern_len', $type => 'pattern_step', $type => 'hydraulic_step', size_t => 'steps' );
        record_class( "EpsCurves$type", opaque => 'counts', size_t => 'counts_len', opaque => 'values', size_t => 'values_len' );
        record_class( "EpsBuffers$type", opaque => 'work', size_t => 'work_len', opaque => 'scratch', size_t => 'scratch_len' );
        record_class( "EpsResults$type", map { ( opaque => $_, size_t => "${_}_len" ) } qw(heads flows levels) );
        record_class( "Stats$type", size_t => 'iterations', $type => 'change', ( $type eq 'float' && $ffi->sizeof('size_t') == 8 ? ( uint32 => '_pad' ) : () ) );
        for my $name (qw(Network Tables)) {
            my @names = $name eq 'Network' ? qw(junctions fixed pipes scratch)
                : qw(junction_ids junctions reservoir_ids reservoirs tank_ids tanks pipe_ids pipes scratch);
            record_class( "$name$type", map { ( opaque => $_, size_t => "${_}_len" ) } @names );
        }
    }
    return $ffi;
}
sub hash_record {
    my ( $name, $object ) = @_; return { map { $_ => $object->$_ } grep { $_ ne '_pad' } @{ $layout{$name} } };
}
sub buffer {
    my ( $bytes, $keep ) = @_;
    $bytes .= "\0"; push @{$keep}, \$bytes; return FFI::Platypus::Buffer::scalar_to_pointer( ${ $keep->[-1] } );
}
sub slice {
    my ( $bytes, $len, $keep ) = @_; return record_class('Slice')->new( data => buffer( $bytes, $keep ), len => $len );
}
sub models {
    my ( $name, $data, $type, $keep ) = @_; my %sizes = ( junctions => "Junction$type", fixed => "Fixed$type", reservoirs => "Fixed$type",
        tanks => "Tank$type", pipes => "Pipe$type" ); my %fields;
    for my $field ( @{ $layout{"$name$type"} } ) {
        next if $field =~ m{_len\z}msx; my $items = $data->{$field} // []; my $bytes = $field eq 'scratch' ? "\0" x $data->{_scratch}
            : $name eq 'Tables' ? "\0" x ( @{$items} * record_class( $sizes{$field} // 'Slice' )->_ffi_record_size )
            : join q{}, map { ${ record_class( $sizes{$field} // 'Slice' )->new( %{$_} ) } } @{$items};
        $fields{$field} = buffer( $bytes, $keep );
        $fields{"${field}_len"} = $field eq 'scratch' ? length($bytes) : scalar @{$items};
    }
    return record_class("$name$type")->new(%fields);
}
sub read_tables {
    my ( $tables, $object, $type ) = @_; my %classes = ( junctions => "Junction$type", reservoirs => "Fixed$type", tanks => "Tank$type", pipes => "Pipe$type" );
    for my $field ( keys %{$tables} ) {
        next if $field eq '_scratch'; my $class = record_class( $classes{$field} // 'Slice' ); my @items; my $length = "${field}_len";
        for my $index ( 0 .. $object->$length - 1 ) {
            my $bytes = FFI::Platypus::Buffer::buffer_to_scalar( $object->$field + $index * $class->_ffi_record_size, $class->_ffi_record_size );
            my $item = bless \$bytes, $class; push @items, $classes{$field} ? hash_record( $classes{$field}, $item )
                : FFI::Platypus::Buffer::buffer_to_scalar( $item->data, $item->len );
        }
        @{ $tables->{$field} } = @items;
    }
    return;
}
sub loss_closure {
    my ( $api, $loss, $pack, $exception ) = @_; return $api->closure( sub {
        my ( $index, $q, $pointer ) = @_; my $bytes; my $ok = eval { my $pair = $loss->( $index, $q ); croak "loss must return two values" if ref $pair ne 'ARRAY' || @{$pair} != 2; $bytes = pack $pack, @{$pair}; 1; };
        if ( !$ok ) { ${$exception} = $@; $bytes = pack $pack, ('NaN' + 0) x 2; }
        my ( $source, $len ) = FFI::Platypus::Buffer::scalar_to_buffer($bytes);
        FFI::Platypus::Memory::memcpy( $pointer, $source, $len );
    } );
}
sub flat { my @values = @_; return map { ref $_ ? flat( @{$_} ) : $_ } @values; }
sub simple_args {
    my ( $name, $args, $context, @values ) = @_; my ( $type, $pack, $types, $call, $keep ) = @{$context}; my %records = ( tank => 'Tank', pipe => 'Pipe', law => 'Law' ); my @names = split /[ ]/msx, $args;
    for my $index ( 0 .. $#values ) {
        my $value = $values[$index];
        if ( ref $value eq 'HASH' ) {
            my $class = record_class( $records{ $names[$index] } . $type ); push @{$types}, 'record(' . $class . ')' . ( $names[$index] eq 'law' ? q{} : q{*} ); push @{$call}, $class->new( %{$value} );
        } elsif ( ref $value eq 'ARRAY' ) {
            my $bytes = pack $pack, flat( @{$value} ); push @{$types}, 'opaque'; push @{$call}, buffer( $bytes, $keep );
            if ( $name =~ m{\A(?:pattern_factor|curve_tank)}msx ) { push @{$types}, 'size_t'; push @{$call}, scalar @{$value}; }
        } else { push @{$types}, $name =~ m{\A(?:flow_unit_factor|inp_(?:length|diameter)_factor)\z}msx || $names[$index] eq 'has_event' ? 'sint32' : $type; push @{$call}, $value; }
    }
    return;
}
sub eps_call {
    my ( $context, $v ) = @_; my ( $type, $pack, $types, $call, $keep, $updates ) = @{$context}; my ( $m, %f, %sizes ) = ( $v->{model} );
    %sizes = ( junctions => "Junction$type", reservoirs => "Fixed$type", tanks => "Tank$type", pipes => "Pipe$type" ); my $count = 1;
    for my $field ( sort keys %sizes ) {
        my $items = $m->{$field} // []; my $bytes = join q{}, map { ${ record_class( $sizes{$field} )->new( %{$_} ) } } @{$items};
        $f{$field} = buffer( $bytes, $keep ); $f{"${field}_len"} = scalar @{$items}; $count += @{$items};
    }
    my $pattern = $m->{pattern} // []; my $bytes = pack $pack, @{$pattern}; my $steps = $m->{steps} // 0;
    @f{qw(law_kind law_viscosity pattern pattern_len pattern_step hydraulic_step steps)} = ( $m->{law}{kind}, $m->{law}{viscosity}, buffer( $bytes, $keep ), scalar @{$pattern}, $m->{pattern_step}, $m->{hydraulic_step}, $steps );
    my $curves = $v->{curves}; my $extra = 0;
    if ( defined $curves ) {
        my @counts = map { scalar @{$_} } @{$curves}; my @flat = map { @{$_} } map { @{$_} } @{$curves}; $extra = 32 * ( 1 + @counts ) + 16 * ( @flat / 2 );
        $curves = record_class("EpsCurves$type")->new( counts => buffer( pack( 'Q*', @counts ), $keep ), counts_len => scalar @counts, values => buffer( pack( $pack, @flat ), $keep ), values_len => scalar @flat );
    }
    my $scratch = "\0" x ( ( 256 + 8 * ( $steps + 1 ) ) * $count + $extra ); my %b = ( scratch => buffer( $scratch, $keep ), scratch_len => length $scratch );
    my %r; my @parts = ( [ \%b, $v->{buffers}, 'work' ], [ \%r, $v->{results}, qw(heads flows levels) ] );
    for my $part (@parts) {
        my ( $target, $source, @fields ) = @{$part};
        for my $field (@fields) {
            my $array = $source->{$field}; my $data = pack $pack, @{$array}; $target->{$field} = buffer( $data, $keep ); $target->{"${field}_len"} = scalar @{$array}; push @{$updates}, [ $array, $keep->[-1] ];
        }
    }
    push @{$types}, map { 'record(' . record_class("$_$type") . ')' } 'EpsModel', ( defined $curves ? 'EpsCurves' : () ), qw(Options EpsBuffers EpsResults);
    push @{$call}, record_class("EpsModel$type")->new(%f), ( defined $curves ? $curves : () ), record_class("Options$type")->new( %{ $v->{options} } ), record_class("EpsBuffers$type")->new(%b), record_class("EpsResults$type")->new(%r);
    return;
}
sub complex_call {
    my ( $context, @values ) = @_; my ( $args, $mode, $type, $pack, $types, $call, $keep, $updates ) = @{$context}; my ( $out, $exception ); my %v; @v{ split /[ ]/msx, $args } = @values;
        if ( $mode eq 'eps' || $mode eq 'epscurve' ) { eps_call( [ $type, $pack, $types, $call, $keep, $updates ], \%v ); return ( undef, undef ); }
        if ( exists $v{text} ) {
            my $bytes = encode( 'UTF-8', $v{text} ); push @{$types}, 'opaque', 'size_t'; push @{$call}, buffer( $bytes, $keep ), length($bytes);
            if ( $mode eq 'read' ) {
                my $n = 1; $n += @{ $v{tables}->{$_} // [] } for qw(junctions reservoirs tanks pipes);
                my %input = ( %{ $v{tables} }, _scratch => 256 * $n ); push @{$types}, 'record(' . record_class("Tables$type") . ')';
                my $tables = models( 'Tables', \%input, $type, $keep ); push @{$call}, $tables; push @{$updates}, [ $v{tables}, $tables, $type ];
            }
        }
        if ( exists $v{net} ) {
            my $n = 1; $n += @{ $v{net}->{$_} // [] } for qw(junctions fixed pipes);
            my %net = ( %{ $v{net} }, _scratch => 256 * $n ); push @{$types}, 'record(' . record_class("Network$type") . ')'; push @{$call}, models( 'Network', \%net, $type, $keep );
        }
        if ( $mode eq 'gga' ) {
            push @{$types}, "(size_t,$type,opaque,opaque)->void", 'opaque', 'record(' . record_class("Options$type") . ')'; push @{$call}, loss_closure( loader(), $v{loss}, $pack, \$exception ), undef, record_class("Options$type")->new( %{ $v{options} } );
        }
        for my $field ( grep { exists $v{$_} } qw(a b work heads flows) ) {
            my $bytes = pack $pack, @{ $v{$field} }; my $pointer = buffer( $bytes, $keep ); push @{$types}, 'opaque', 'size_t'; push @{$call}, $pointer, scalar @{ $v{$field} }; push @{$updates}, [ $v{$field}, $keep->[-1] ];
        }
        if ( $mode eq 'ldlt' ) {
            push @{$types}, 'record(' . record_class('Slice') . ')'; push @{$call}, slice( "\0" x ( 64 + 16 * ( @{ $v{a} } + @{ $v{b} } ) ),
                64 + 16 * ( @{ $v{a} } + @{ $v{b} } ), $keep );
        }
        my %outputs = ( counts => 'Counts', read => 'Parsed', gga => "Stats$type" );
        if ( $outputs{$mode} ) {
            $out = record_class( $outputs{$mode} )->new; push @{$types}, 'record(' . record_class( $outputs{$mode} ) . ')*'; push @{$call}, $out;
        }
    return ( $out, \$exception );
}
sub controls_call {
    my ( $name, $args, $single, @values ) = @_; my ( $api, $type, $pack ) = ( loader(), $single ? 'float' : 'double', $single ? 'f*' : 'd*' );
    my ( @types, @call, @keep, @updates, %v ); @v{ split /[ ]/msx, $args } = @values; my $links = $name eq 'controls_apply_rules' ? $v{next} : $v{links}; my $total = 0;
    for my $field ( split /[ ]/msx, $args ) {
        my $value = $v{$field};
        if ( $field eq 'has_previous' ) { push @types, 'sint32'; push @call, $value; next; }
        if ( !ref $value ) { push @types, $type; push @call, $value; next; }
        $total += @{$value}; push @types, 'opaque'; push @call, buffer( pack( $pack, @{$value} ), \@keep );
        if ( $field eq 'links' || $field eq 'next' ) { push @updates, [ $value, $keep[-1] ] if $field eq ( $name eq 'controls_apply_rules' ? 'next' : 'links' ); }
        if ( ( $field eq 'links' || $field eq 'next' ) && $name eq 'controls_apply_rules' ) { next; }
        push @types, 'size_t'; push @call, $field eq 'links' || $field eq 'next' ? scalar( @{$value} ) / 2 : scalar @{$value};
    }
    if ( $name eq 'controls_apply_rules' ) { push @types, 'size_t'; push @call, scalar( @{$links} ) / 2; }
    my $size = 1024 + 128 * ( $total + 1 ); my $out = [0];
    push @types, 'record(' . record_class('Slice') . ')', 'size_t[1]', 'record(' . record_class('Detail') . ')*'; my $detail = record_class('Detail')->new;
    push @call, slice( "\0" x $size, $size, \@keep ), $out, $detail;
    my $status = $api->function( 'rm_fluidnetwork_' . $name . ( $single ? '_f32' : q{} ), \@types, 'sint32' )->call(@call);
    Math::RiceMath::FluidNetwork::Error->throw( $status, $detail ) if $status;
    for my $update (@updates) { @{ $update->[0] } = unpack $pack, substr ${ $update->[1] }, 0, -1; }
    return $out->[0];
}
sub pcg_call {
    my ( $name, $single, @v ) = @_; my ( $row_ptr, $col, $val, $b, $x, $tol, $max_iter ) = @v;
    my ( $api, $type, $pack ) = ( loader(), $single ? 'float' : 'double', $single ? 'f*' : 'd*' ); my ( @keep, $detail, $out );
    my $n = @{$b}; my @work = (0) x ( 4 * $n ); $out = [0]; $detail = record_class('Detail')->new;
    my $xb = buffer( pack( $pack, @{$x} ), \@keep ); my $xk = $keep[-1];
    my @call = ( buffer( pack( 'Q*', @{$row_ptr} ), \@keep ), scalar @{$row_ptr}, buffer( pack( 'Q*', @{$col} ), \@keep ), buffer( pack( $pack, @{$val} ), \@keep ), scalar @{$col},
        buffer( pack( $pack, @{$b} ), \@keep ), $n, $xb, buffer( pack( $pack, @work ), \@keep ), scalar @work, $tol, $max_iter, $out, $detail );
    my @types = ( 'opaque', 'size_t', 'opaque', 'opaque', 'size_t', 'opaque', 'size_t', 'opaque', 'opaque', 'size_t', $type, 'size_t', 'size_t[1]', 'record(' . record_class('Detail') . ')*' );
    my $status = $api->function( 'rm_fluidnetwork_' . $name . ( $single ? '_f32' : q{} ), \@types, 'sint32' )->call(@call);
    Math::RiceMath::FluidNetwork::Error->throw( $status, $detail ) if $status;
    @{$x} = unpack $pack, substr ${$xk}, 0, -1;
    return $out->[0];
}
sub text_of {
    my ($text) = @_; return FFI::Platypus::Buffer::buffer_to_scalar( $text->data, $text->len );
}
sub section_call {
    my ( $name, $single, @values ) = @_; my ( $api, $type, $pack ) = ( loader(), $single ? 'float' : 'double', $single ? 'f*' : 'd*' );
    my ( @types, @call, @keep ); my $bytes = encode( 'UTF-8', shift @values ); my $detail = record_class('Detail')->new;
    push @types, 'opaque', 'size_t'; push @call, buffer( $bytes, \@keep ), length $bytes; my ( $out, $count, $class );
    if ( $name eq 'inp_pattern_read' || $name eq 'inp_curve_read' ) {
        my ( $id, $capacity ) = @values; my $idbytes = encode( 'UTF-8', $id ); my $width = $name eq 'inp_curve_read' ? 2 : 1;
        $out = pack $pack, (0) x ( $width * $capacity ); $count = [0];
        push @types, 'opaque', 'size_t', 'opaque', 'size_t', 'size_t[1]'; push @call, buffer( $idbytes, \@keep ), length $idbytes, buffer( $out, \@keep ), $capacity, $count;
        $out = $keep[-1];
    } else {
        $class = record_class( { inp_times_read => 'InpTimes', inp_pump_read => 'InpPump', inp_valve_read => 'InpValve' }->{$name} . $type );
        if ( $name ne 'inp_times_read' ) { push @types, 'size_t'; push @call, $values[0]; }
        $out = $class->new; push @types, 'record(' . $class . ')*'; push @call, $out;
    }
    push @types, 'record(' . record_class('Detail') . ')*'; push @call, $detail;
    my $status = $api->function( 'rm_fluidnetwork_' . $name . ( $single ? '_f32' : q{} ), \@types, 'sint32' )->call(@call);
    Math::RiceMath::FluidNetwork::Error->throw( $status, $detail ) if $status;
    if ( $name eq 'inp_pattern_read' ) { return [ ( unpack $pack, substr ${$out}, 0, -1 )[ 0 .. $count->[0] - 1 ] ]; }
    if ( $name eq 'inp_curve_read' ) {
        my @flat = unpack $pack, substr ${$out}, 0, -1; return [ map { [ @flat[ 2 * $_, 2 * $_ + 1 ] ] } 0 .. $count->[0] - 1 ];
    }
    return hash_record( 'InpTimes' . $type, $out ) if $name eq 'inp_times_read';
    return if !$out->found;
    my @fields = @{ $layout{ ( $name eq 'inp_pump_read' ? 'InpPump' : 'InpValve' ) . $type } }; my %result;
    for my $field ( grep { $_ !~ m{\A_pad\z|_len\z}msx } @fields ) {
        if ( $field =~ m{\A(.+)_data\z}msx ) { my ( $text, $length ) = ( $1, $1 . '_len' ); $result{$text} = FFI::Platypus::Buffer::buffer_to_scalar( $out->$field, $out->$length ); }
        else { $result{$field} = $out->$field; }
    }
    return \%result;
}
sub array_call {
    my ( $name, $args, $single, @values ) = @_; my ( $api, $type, $pack ) = ( loader(), $single ? 'float' : 'double', $single ? 'f*' : 'd*' );
    my ( @types, @call, @keep ); my @names = split /[ ]/msx, $args; my $length;
    for my $index ( 0 .. $#values ) {
        my $value = $values[$index];
        if ( ref $value ne 'ARRAY' ) { push @types, $type; push @call, $value; next; }
        bad_input( $names[$index], 'must have the same length as the first array' ) if defined $length && $length != @{$value};
        $length = scalar @{$value}; push @types, 'opaque'; push @call, buffer( pack( $pack, @{$value} ), \@keep );
        if ( $index < $#values && ref $values[ $index + 1 ] eq 'ARRAY' ) { next; }
        push @types, 'size_t'; push @call, $length;
    }
    my $out = [0]; my $detail = record_class('Detail')->new;
    push @types, "$type\[1]", 'record(' . record_class('Detail') . ')*'; push @call, $out, $detail;
    my $status = $api->function( 'rm_fluidnetwork_' . $name . ( $single ? '_f32' : q{} ), \@types, 'sint32' )->call(@call);
    Math::RiceMath::FluidNetwork::Error->throw( $status, $detail ) if $status;
    return $out->[0];
}
sub bad_input {
    my ( $field, $reason ) = @_; my $class = 'Math::RiceMath::FluidNetwork::Error::InvalidInput';
    croak bless { status => 1, kind => 1, kind_name => 'invalid_input', field => $field, reason => $reason, position => undef, message => "invalid_input: $field: $reason" }, $class;
}
sub measured_input {
    my ( $value, $name ) = @_;
    return ( $value, 0 ) if !ref $value;
    my $foreign = blessed($value) && ( ref($value) =~ m{Uncertain}msx || $value->can('add') || $value->can('mul') );
    bad_input( $name, 'correlation loss: pass { value => ..., std_dev => ... } and use the gradient' ) if $foreign;
    bad_input( $name, 'must be a number or { value => ..., std_dev => ... }' ) if ref $value ne 'HASH' || !looks_like_number( $value->{value} );
    my $dev = $value->{std_dev};
    return ( $value->{value}, defined $dev && !ref $dev && looks_like_number($dev) ? $dev : 'NaN' + 0 );
}
sub measured_call {
    my ( $name, $args, $mode, $single, @values ) = @_; my @names = split /[ ]/msx, $args; my $n = @names; my $k = { pair => 2, trio => 3 }->{$mode} // 1;
    my ( $api, $type ) = ( loader(), $single ? 'float' : 'double' ); my ( @x, @s );
    for my $index ( 0 .. $#values ) { my ( $v, $d ) = measured_input( $values[$index], $names[$index] ); push @x, $v; push @s, $d; }
    my ( $o_value, $o_dev, $o_note, $o_grad ) = ( [ (0) x $k ], [ (0) x $k ], [ (0) x $k ], [ (0) x ( $k * $n ) ] ); my $detail = record_class('Detail')->new;
    my @types = ( "$type\[$n]", "$type\[$n]", 'opaque', "$type\[$k]", "$type\[$k]", "sint32[$k]", "$type\[" . ( $k * $n ) . ']', 'record(' . record_class('Detail') . ')*' );
    my $status = $api->function( 'rm_fluidnetwork_' . $name . '_propagate' . ( $single ? '_f32' : q{} ), \@types, 'sint32' )->call( \@x, \@s, undef, $o_value, $o_dev, $o_note, $o_grad, $detail );
    Math::RiceMath::FluidNetwork::Error->throw( $status, $detail ) if $status;
    my ( @results, %unavailable, @warnings ); my $text = $api->function( 'rm_fluid_network_note_text', ['sint32'], 'string' );
    for my $j ( 0 .. $k - 1 ) {
        my ( $kind, $position ) = ( $o_note->[$j] & 255, int( $o_note->[$j] / 256 ) ); my $input = $position ? $names[ $position - 1 ] : q{};
        if ( $kind == 2 ) { $unavailable{$j} = $text->( $o_note->[$j] ) . ( length $input ? " ($input)" : q{} ); push @results, undef; next; }
        push @warnings, "near_limit: $input" if $kind == 1;
        push @results, { value => $o_value->[$j], std_dev => $o_dev->[$j], gradient => [ @{$o_grad}[ $j * $n .. $j * $n + $n - 1 ] ] };
    }
    carp $_ for @warnings;
    return $results[0] if $k == 1;
    return wantarray ? ( \@results, \%unavailable ) : \@results;
}
sub invoke {
    my ( $name, $args, $mode, $single, @values ) = @_;
    return plain_invoke( $name, $args, $mode, $single, @values ) if !$MEASURED{$name} || !grep { ref $_ eq 'HASH' || blessed $_ } @values;
    croak "Wrong argument count for $name" if @values != split /[ ]/msx, $args;
    return measured_call( $name, $args, $mode, $single, @values );
}
sub plain_invoke {
    my ( $name, $args, $mode, $single, @values ) = @_;
    croak "Wrong argument count for $name" if @values != split /[ ]/msx, $args;
    return pcg_call( $name, $single, @values ) if $mode eq 'pcg';
    return controls_call( $name, $args, $single, @values ) if $mode eq 'controls';
    return section_call( $name, $single, @values ) if $mode eq 'section';
    return array_call( $name, $args, $single, @values ) if $mode eq 'arrays';
    my $api = loader(); my $type = $single ? 'float' : 'double'; my $pack = $single ? 'f*' : 'd*'; my ( @types, @call, @keep, @updates, $out, $exception );
    my %width = ( scalar => 1, size => 1, pair => 2, trio => 3, event => 2 );
    if ( $width{$mode} ) {
        my $output_type = $mode eq 'size' ? 'size_t' : $type;
        if ( $mode eq 'size' ) { @types = ('size_t') x @values; @call = @values; } else { simple_args( $name, $args, [ $type, $pack, \@types, \@call, \@keep ], @values ); }
        $out = [ (0) x $width{$mode} ]; push @types, "$output_type\[" . @{$out} . "\]"; push @call, $out;
    } else {
        ( $out, $exception ) = complex_call( [ $args, $mode, $type, $pack, \@types, \@call, \@keep, \@updates ], @values );
    }
    my $detail = record_class('Detail')->new; push @types, 'record(' . record_class('Detail') . ')*'; push @call, $detail;
    my $status = $api->function( 'rm_fluidnetwork_' . $name . ( $single ? '_f32' : q{} ), \@types, 'sint32' )->call(@call);
    croak ${$exception} if $exception && defined ${$exception};
    Math::RiceMath::FluidNetwork::Error->throw( $status, $detail ) if $status;
    for my $update (@updates) {
        if ( ref $update->[0] eq 'HASH' ) { read_tables( @{$update} ); }
        else { @{ $update->[0] } = unpack $pack, substr ${ $update->[1] }, 0, -1; }
    }
    return result_value( $mode, $type, $out );
}
sub result_value {
    my ( $mode, $type, $out ) = @_; return $out->[1] ? $out->[0] : undef if $mode eq 'event';
    return $mode eq 'pair' || $mode eq 'trio' ? $out : $out->[0] if ref $out eq 'ARRAY'; my %outputs = ( counts => 'Counts', read => 'Parsed', gga => "Stats$type" );
    return hash_record( $outputs{$mode}, $out ) if $out;
    return;
}
1;
#>>>
__END__
=head1 NAME

Math::RiceMath::FluidNetwork::FFI - Internal C ABI marshaling

=head1 DESCRIPTION

Internal loader, records and call adapter. Each call owns its buffers and error detail.

=cut
