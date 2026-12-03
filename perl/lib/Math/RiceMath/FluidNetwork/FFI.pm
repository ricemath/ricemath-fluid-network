package Math::RiceMath::FluidNetwork::FFI;
use strict;
use warnings;
use File::Basename qw(dirname);
use File::Spec ();
use Encode qw(encode);
use Math::RiceMath::FluidNetwork::Error ();
my ( $ffi, %layout );
sub record {
    my ( $name, @fields ) = @_;
    my $class = __PACKAGE__ . '::' . $name;
    if (@fields) {
        $layout{$name} = [ map { $fields[ 2 * $_ + 1 ] } 0 .. @fields / 2 - 1 ];
        ## no critic (BuiltinFunctions::ProhibitStringyEval) -- Record layout uses the caller package.
        eval "package $class; FFI::Platypus::Record::record_layout_1(\@fields); 1;" or die $@;
    }
    return $class;
}
sub loader {
    return $ffi if $ffi;
    my $root = dirname(__FILE__);
    $root = dirname($root) for 1 .. 6;
    my $fallback = File::Spec->catfile( $root, 'target', 'release',
        'libricemath_fluid_network_capi.' . ( $^O eq 'darwin' ? 'dylib' : 'so' ) );
    my $path = $ENV{RICEMATH_FLUID_NETWORK_LIB} // $fallback;
    if ( !-f $path ) {
        die bless { message => "Library not found: RICEMATH_FLUID_NETWORK_LIB=$path; fallback=$fallback" },
            'Math::RiceMath::FluidNetwork::Error::LibraryNotFound';
    }
    require FFI::Platypus;
    require FFI::Platypus::Record;
    require FFI::Platypus::Buffer;
    require FFI::Platypus::Memory;
    $ffi = FFI::Platypus->new( api => 2 );
    $ffi->lib($path);
    record( 'Slice', opaque => 'data', size_t => 'len' );
    record( 'Detail', sint32 => 'code', uint32 => 'set', uint64 => 'expected', uint64 => 'found',
        uint64 => 'index', double => 'expected_value', double => 'found_value',
        'string(32)' => 'field', 'string(128)' => 'reason' );
    record( 'Counts', map { ( size_t => $_ ) } qw(junctions reservoirs tanks pipes) );
    record( 'Parsed', sint32 => 'units', sint32 => 'headloss' );
    for my $type (qw(double float)) {
        record( "Junction$type", $type => 'elevation', $type => 'demand' );
        record( "Fixed$type", $type => 'head' );
        record( "Tank$type", map { ( $type => $_ ) } qw(elevation init_level min_level max_level diameter) );
        record( "Pipe$type", size_t => 'start', size_t => 'end',
            ( map { ( $type => $_ ) } qw(length diameter roughness minor_loss) ), sint32 => 'open' );
        record( "Options$type", $type => 'tolerance', size_t => 'max_iterations' );
        record( "Stats$type", size_t => 'iterations', $type => 'change' );
        for my $name (qw(Network Tables)) {
            my @names = $name eq 'Network' ? qw(junctions fixed pipes scratch)
                : qw(junction_ids junctions reservoir_ids reservoirs tank_ids tanks pipe_ids pipes scratch);
            record( "$name$type", map { ( opaque => $_, size_t => "${_}_len" ) } @names );
        }
    }
    return $ffi;
}
sub hash_record {
    my ( $name, $object ) = @_;
    return { map { $_ => $object->$_ } @{ $layout{$name} } };
}
sub buffer {
    my ( $bytes, $keep ) = @_;
    $bytes .= "\0";
    push @{$keep}, \$bytes;
    return FFI::Platypus::Buffer::scalar_to_pointer( ${ $keep->[-1] } );
}
sub slice {
    my ( $bytes, $len, $keep ) = @_;
    return record('Slice')->new( data => buffer( $bytes, $keep ), len => $len );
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
            : join q{}, map { ${ record( $sizes{$field} // 'Slice' )->new( %{$_} ) } } @{$items};
        $fields{$field} = buffer( $bytes, $keep );
        $fields{"${field}_len"} = $field eq 'scratch' ? length($bytes) : scalar @{$items};
    }
    return record("$name$type")->new(%fields);
}
sub invoke {
    my ( $name, $args, $mode, $single, @values ) = @_;
    my $api = loader();
    my $type = $single ? 'float' : 'double';
    my $pack = $single ? 'f*' : 'd*';
    my ( @types, @call, @keep, @updates, $out, $exception );
    if ( $mode eq 'scalar' || $mode eq 'pair' || $mode eq 'size' ) {
        @types = ( ( $mode eq 'size' ? 'size_t' : $name eq 'flow_unit_factor' ? 'sint32' : $type ) ) x @values;
        @call = @values;
        my $count = $mode eq 'pair' ? 2 : 1;
        my $output_type = $mode eq 'size' ? 'size_t' : $type;
        $out = [ (0) x $count ];
        push @types, "$output_type\[$count\]";
        push @call, $out;
    } else {
        my %v; @v{ split / /msx, $args } = @values;
        if ( exists $v{text} ) {
            my $bytes = encode( 'UTF-8', $v{text} );
            push @types, 'opaque', 'size_t'; push @call, buffer( $bytes, \@keep ), length($bytes);
            if ( $mode eq 'read' ) {
                my $n = 1; $n += @{ $v{tables}->{$_} // [] } for qw(junctions reservoirs tanks pipes);
                $v{tables}->{_scratch} = 256 * $n;
                push @types, 'record(' . record("Tables$type") . ')';
                push @call, models( 'Tables', $v{tables}, $type, \@keep );
            }
        }
        if ( exists $v{net} ) {
            my $n = 1; $n += @{ $v{net}->{$_} // [] } for qw(junctions fixed pipes);
            my %net = ( %{ $v{net} }, _scratch => 256 * $n );
            push @types, 'record(' . record("Network$type") . ')';
            push @call, models( 'Network', \%net, $type, \@keep );
        }
        if ( $mode eq 'gga' ) {
            my $closure = $api->closure( sub {
                my ( $index, $q, $pointer ) = @_;
                my $pair = eval { $v{loss}->( $index, $q ) };
                if ($@) { $exception = $@; $pair = [ 'NaN' + 0, 'NaN' + 0 ]; }
                my $bytes = pack $pack, @{$pair};
                FFI::Platypus::Memory::memcpy( $pointer, buffer( $bytes, \@keep ), length($bytes) );
            } );
            push @types, "(size_t,$type,opaque,opaque)->void", 'opaque', 'record(' . record("Options$type") . ')';
            push @call, $closure, undef, record("Options$type")->new( %{ $v{options} } );
        }
        for my $field ( grep { exists $v{$_} } qw(a b work heads flows) ) {
            my $bytes = pack $pack, @{ $v{$field} };
            my $pointer = buffer( $bytes, \@keep );
            push @types, 'opaque', 'size_t'; push @call, $pointer, scalar @{ $v{$field} };
            push @updates, [ $v{$field}, $keep[-1] ];
        }
        if ( $mode eq 'ldlt' ) {
            push @types, 'record(' . record('Slice') . ')';
            push @call, slice( "\0" x ( 64 + 16 * ( @{ $v{a} } + @{ $v{b} } ) ),
                64 + 16 * ( @{ $v{a} } + @{ $v{b} } ), \@keep );
        }
        my %outputs = ( counts => 'Counts', read => 'Parsed', gga => "Stats$type" );
        if ( $outputs{$mode} ) {
            $out = record( $outputs{$mode} )->new;
            push @types, 'record(' . record( $outputs{$mode} ) . ')*'; push @call, $out;
        }
    }
    my $detail = record('Detail')->new;
    push @types, 'record(' . record('Detail') . ')*'; push @call, $detail;
    my $status = $api->function( 'rm_fluidnetwork_' . $name . ( $single ? '_f32' : q{} ), \@types, 'sint32' )->call(@call);
    die $exception if defined $exception;
    Math::RiceMath::FluidNetwork::Error->throw( $status, $detail ) if $status;
    for my $update (@updates) { @{ $update->[0] } = unpack $pack, substr ${ $update->[1] }, 0, -1; }
    return $mode eq 'pair' ? $out : $out->[0] if ref $out eq 'ARRAY';
    return hash_record( $mode eq 'counts' ? 'Counts' : $mode eq 'read' ? 'Parsed' : "Stats$type", $out ) if $out;
    return;
}
1;
__END__
=head1 NAME

Math::RiceMath::FluidNetwork::FFI - Internal C ABI marshaling

=head1 DESCRIPTION

Internal loader, records and call adapter. Each call owns its buffers and error detail.

=cut
