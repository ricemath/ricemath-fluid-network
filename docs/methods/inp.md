# Methods: inp

The format subset is written from memory and defined by the module documentation. The EPANET 2.2 user manual was not read.

## inp_counts

Counts data lines in the core sections of the text (junctions, reservoirs, tanks, pipes), with no numeric parsing and no conversion. It returns the counts so that the caller can size the buffers. Defined by the module documentation.

## inp_read

Reads the core sections into the caller slices: each decimal is read as an f64 and rounded to T; units are retained, not converted; ids borrow the text. A planted error gives `Parse` with its line. Gap: the format subset is not checked against its source.

## flow_unit_factor

Returns the number of m^3/s in one flow unit of the file (for example the litre per second is 0.001 m^3/s). The values come from the exact definitions of the units (gallon, foot, litre, day, minute), computed in f64 and rounded to T. This is a definition table.
