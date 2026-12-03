package Math::RiceMath::FluidNetwork;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::FluidNetwork - Perl binding of the ricemath fluid network C library

=head1 SYNOPSIS

    use Math::RiceMath::FluidNetwork ();
    print $Math::RiceMath::FluidNetwork::VERSION, "\n";

=head1 DESCRIPTION

This dist binds the C library built by the C<capi/> crate with L<FFI::Platypus>.
This part holds the dist, the lint configuration and the gate steps; later parts
add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
