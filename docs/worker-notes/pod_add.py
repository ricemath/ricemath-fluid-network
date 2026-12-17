import sys
p = 'perl/lib/Math/RiceMath/FluidNetwork.pm'
s = open(p).read()
H = '=' + 'head2'
i = s.index(H + ' eps_run_f32')
k = s.index('\n=' + 'head1', i)
enc = "Records are flat lists of numbers. See docs/expansion/x30-pumps-and-valves-in-the-solv.md, section Flat encoding of controls."


def sec(n, call, inp):
    return (
        f"\n{H} {n}\n\nChecks the simple controls and the rules of a set of links and changes their open state and settings. "
        f"B<Call:> C<{call}>. B<Inputs:> {inp} {enc} B<Returns:> The changed flag, 0 or 1. B<Errors:> InvalidInput, NoValue. "
        f"B<Example:> C<< my \\$changed = {call}; >>\n"
        f"\n{H} {n}_f32\n\nSingle precision form of L</{n}>. B<Call:> C<{n}_f32(...)>. B<Inputs:> See L</{n}>; floating inputs round to float32. "
        f"B<Returns:> The same type. B<Errors:> See L</{n}>. B<Example:> See L</{n}>.\n"
    )


add = sec("controls_apply_time", "controls_apply_time($elevations, $fixed, $simple, $rules, $previous, $has_previous, $time, $links)",
          "The first four are number lists. C<previous> is the earlier time, used when C<has_previous> is 1. C<links> is a list of open, setting pairs and changes only on success.")
add += sec("controls_apply_pressure", "controls_apply_pressure($elevations, $fixed, $simple, $rules, $heads, $links)",
           "The first four are number lists. C<heads> are the junction heads in m. C<links> changes only on success.")
add += sec("controls_apply_rules", "controls_apply_rules($elevations, $fixed, $simple, $rules, $heads, $time, $links, $next)",
           "The first four are number lists. C<heads> are the junction heads in m. C<links> is read. C<next> receives the new pairs only on success.")
s = s[:k] + "\n" + add.rstrip("\n") + "\n" + s[k:]
open(p, 'w').write(s)
