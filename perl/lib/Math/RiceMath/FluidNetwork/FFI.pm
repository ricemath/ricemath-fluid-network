package Math::RiceMath::FluidNetwork::FFI;
use strict;
use warnings;
use File::Basename qw(dirname);
use File::Spec ();
use Encode qw(encode);
use Carp qw(croak);
use Math::RiceMath::FluidNetwork::Error ();
my ( $ffi, %layout );
sub record_class {
    my ( $name, @fields ) = @_;
    my $class = __PACKAGE__ . '::' . $name;
    if (@fields) {
        $layout{$name} = [ map { $fields[ 2 * $_ + 1 ] } 0 .. @fields / 2 - 1 ];
        ## no critic (BuiltinFunctions::ProhibitStringyEval) -- Record layout uses the caller package.
        eval "package $class; FFI::Platypus::Record::record_layout_1(\@fields); 1;" or croak $@;
    }
    return $class;
}
sub loader {
    return $ffi if $ffi;
    my $root = dirname(__FILE__);
    $root = dirname($root) for 1 .. 5;
    my $fallback = File::Spec->catfile( $root, 'target', 'release',
        'libricemath_fluid_network_capi.' . ( $^O eq 'darwin' ? 'dylib' : 'so' ) );
    my $path = $ENV{RICEMATH_FLUID_NETWORK_LIB} // $fallback;
    if ( !-f $path ) {
        croak bless { message => "Library not found: RICEMATH_FLUID_NETWORK_LIB=$path; fallback=$fallback" },
            'Math::RiceMath::FluidNetwork::Error::LibraryNotFound';
    }
    require FFI::Platypus;
    require FFI::Platypus::Record;
    require FFI::Platypus::Buffer;
    require FFI::Platypus::Memory;
    $ffi = FFI::Platypus->new( api => 2 );
    $ffi->lib($path);
    record_class( 'Slice', opaque => 'data', size_t => 'len' );
    record_class( 'Detail', sint32 => 'code', uint32 => 'set', uint64 => 'expected', uint64 => 'found',
        uint64 => 'index', double => 'expected_value', double => 'found_value',
        'string(32)' => 'field', 'string(128)' => 'reason' );
    record_class( 'Counts', map { ( size_t => $_ ) } qw(junctions reservoirs tanks pipes) );
    record_class( 'Parsed', sint32 => 'units', sint32 => 'headloss' );
    for my $type (qw(double float)) {
        record_class( "Junction$type", $type => 'elevation', $type => 'demand' );
        record_class( "Fixed$type", $type => 'head' );
        record_class( "Tank$type", map { ( $type => $_ ) } qw(elevation init_level min_level max_level diameter) );
        record_class( "Pipe$type", size_t => 'start', size_t => 'end',
            ( map { ( $type => $_ ) } qw(length diameter roughness minor_loss) ), sint32 => 'open', uint32 => '_pad' );
        record_class( "Options$type", $type => 'tolerance', size_t => 'max_iterations' );
        record_class( "Stats$type", size_t => 'iterations', $type => 'change', ( $type eq 'float' ? ( uint32 => '_pad' ) : () ) );
        for my $name (qw(Network Tables)) {
            my @names = $name eq 'Network' ? qw(junctions fixed pipes scratch)
                : qw(junction_ids junctions reservoir_ids reservoirs tank_ids tanks pipe_ids pipes scratch);
            record_class( "$name$type", map { ( opaque => $_, size_t => "${_}_len" ) } @names );
        }
    }
    return $ffi;
}
sub hash_record {
    my ( $name, $object ) = @_;
    return { map { $_ => $object->$_ } grep { $_ ne '_pad' } @{ $layout{$name} } };
}
sub buffer {
    my ( $bytes, $keep ) = @_;
    $bytes .= "\0";
    push @{$keep}, \$bytes;
    return FFI::Platypus::Buffer::scalar_to_pointer( ${ $keep->[-1] } );
}
sub slice {
    my ( $bytes, $len, $keep ) = @_;
    return record_class('Slice')->new( data => buffer( $bytes, $keep ), len => $len );
}
sub models {
    my ( $name, $data, $type, $keep ) = @_;
    my %sizes = ( junctions => "Junction$type", fixed => "Fixed$type", reservoirs => "Fixed$type",
        tanks => "Tank$type", pipes => "Pipe$type" );
    my %fields;
    for my $field ( @{ $layout{"$name$type"} } ) {
        next if $field =~ m{_len\z}msx;
        my $items = $data->{$field} // [];
        my $bytes = $field eq 'scratch' ? "\0" x $data->{_scratch}
            : $name eq 'Tables' ? "\0" x ( @{$items} * record_class( $sizes{$field} // 'Slice' )->_ffi_record_size )
            : join q{}, map { ${ record_class( $sizes{$field} // 'Slice' )->new( %{$_} ) } } @{$items};
        $fields{$field} = buffer( $bytes, $keep );
        $fields{"${field}_len"} = $field eq 'scratch' ? length($bytes) : scalar @{$items};
    }
    return record_class("$name$type")->new(%fields);
}
sub read_tables {
    my ( $tables, $object, $type ) = @_;
    my %classes = ( junctions => "Junction$type", reservoirs => "Fixed$type", tanks => "Tank$type", pipes => "Pipe$type" );
    for my $field ( keys %{$tables} ) {
        next if $field eq '_scratch';
        my $class = record_class( $classes{$field} // 'Slice' );
        my @items;
        my $length = "${field}_len";
        for my $index ( 0 .. $object->$length - 1 ) {
            my $bytes = FFI::Platypus::Buffer::buffer_to_scalar( $object->$field + $index * $class->_ffi_record_size, $class->_ffi_record_size );
            my $item = bless \$bytes, $class;
            push @items, $classes{$field} ? hash_record( $classes{$field}, $item )
                : FFI::Platypus::Buffer::buffer_to_scalar( $item->data, $item->len );
        }
        @{ $tables->{$field} } = @items;
    }
    return;
}
sub loss_closure {
    my ( $api, $loss, $pack, $exception ) = @_;
    return $api->closure( sub {
        my ( $index, $q, $pointer ) = @_;
        my $bytes;
        my $ok = eval { $bytes = pack $pack, @{ $loss->( $index, $q ) }; 1; };
        if ( !$ok ) { ${$exception} = $@; $bytes = pack $pack, ('NaN' + 0) x 2; }
        my ( $source, $len ) = FFI::Platypus::Buffer::scalar_to_buffer($bytes);
        FFI::Platypus::Memory::memcpy( $pointer, $source, $len );
    } );
}
sub complex_call {
    my ( $context, @values ) = @_;
    my ( $args, $mode, $type, $pack, $types, $call, $keep, $updates ) = @{$context};
    my ( $out, $exception );

        my %v; @v{ split /[ ]/msx, $args } = @values;
        if ( exists $v{text} ) {
            my $bytes = encode( 'UTF-8', $v{text} );
            push @{$types}, 'opaque', 'size_t'; push @{$call}, buffer( $bytes, $keep ), length($bytes);
            if ( $mode eq 'read' ) {
                my $n = 1; $n += @{ $v{tables}->{$_} // [] } for qw(junctions reservoirs tanks pipes);
                my %input = ( %{ $v{tables} }, _scratch => 256 * $n );
                push @{$types}, 'record(' . record_class("Tables$type") . ')';
                my $tables = models( 'Tables', \%input, $type, $keep );
                push @{$call}, $tables;
                push @{$updates}, [ $v{tables}, $tables, $type ];
            }
        }
        if ( exists $v{net} ) {
            my $n = 1; $n += @{ $v{net}->{$_} // [] } for qw(junctions fixed pipes);
            my %net = ( %{ $v{net} }, _scratch => 256 * $n );
            push @{$types}, 'record(' . record_class("Network$type") . ')';
            push @{$call}, models( 'Network', \%net, $type, $keep );
        }
        if ( $mode eq 'gga' ) {
            push @{$types}, "(size_t,$type,opaque,opaque)->void", 'opaque', 'record(' . record_class("Options$type") . ')';
            push @{$call}, loss_closure( loader(), $v{loss}, $pack, \$exception ), undef, record_class("Options$type")->new( %{ $v{options} } );
        }
        for my $field ( grep { exists $v{$_} } qw(a b work heads flows) ) {
            my $bytes = pack $pack, @{ $v{$field} };
            my $pointer = buffer( $bytes, $keep );
            push @{$types}, 'opaque', 'size_t'; push @{$call}, $pointer, scalar @{ $v{$field} };
            push @{$updates}, [ $v{$field}, $keep->[-1] ];
        }
        if ( $mode eq 'ldlt' ) {
            push @{$types}, 'record(' . record_class('Slice') . ')';
            push @{$call}, slice( "\0" x ( 64 + 16 * ( @{ $v{a} } + @{ $v{b} } ) ),
                64 + 16 * ( @{ $v{a} } + @{ $v{b} } ), $keep );
        }
        my %outputs = ( counts => 'Counts', read => 'Parsed', gga => "Stats$type" );
        if ( $outputs{$mode} ) {
            $out = record_class( $outputs{$mode} )->new;
            push @{$types}, 'record(' . record_class( $outputs{$mode} ) . ')*'; push @{$call}, $out;
        }
    return ( $out, \$exception );
}
sub invoke {
    my ( $name, $args, $mode, $single, @values ) = @_;
    my $api = loader();
    my $type = $single ? 'float' : 'double';
    my $pack = $single ? 'f*' : 'd*';
    my ( @types, @call, @keep, @updates, $out, $exception );
    if ( $mode eq 'scalar' || $mode eq 'pair' || $mode eq 'size' ) {
        my $output_type = $mode eq 'size' ? 'size_t' : $type;
        @types = ( $mode eq 'size' ? 'size_t' : $name eq 'flow_unit_factor' ? 'sint32' : $type ) x @values;
        $out = [ (0) x ( $mode eq 'pair' ? 2 : 1 ) ];
        push @types, "$output_type\[" . @{$out} . "\]"; @call = ( @values, $out );
    } else {
        ( $out, $exception ) = complex_call( [ $args, $mode, $type, $pack, \@types, \@call, \@keep, \@updates ], @values );
    }
    my $detail = record_class('Detail')->new;
    push @types, 'record(' . record_class('Detail') . ')*'; push @call, $detail;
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
    my ( $mode, $type, $out ) = @_;
    return $mode eq 'pair' ? $out : $out->[0] if ref $out eq 'ARRAY';
    my %outputs = ( counts => 'Counts', read => 'Parsed', gga => "Stats$type" );
    return hash_record( $outputs{$mode}, $out ) if $out;
    return;
}
1;
__END__
=head1 NAME

Math::RiceMath::FluidNetwork::FFI - Internal C ABI marshaling

=head1 DESCRIPTION

Internal loader, records and call adapter. Each call owns its buffers and error detail.

=cut
