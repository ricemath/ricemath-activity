package Math::RiceMath::Activity;

use strict;
use warnings;

use Exporter 'import';

our $VERSION = 'v0.1.2';
our @EXPORT_OK;
use Math::RiceMath::Activity::FFI;
use Math::RiceMath::Activity::Uncertain;
my @functions = (
    [qw(unifac_dt_work_len rm_activity_unifac_dt_work_len g)],
    [qw(unifac_dn_work_len rm_activity_unifac_dn_work_len g)],
    [qw(unifac_ln_gamma_dt rm_activity_unifac_ln_gamma_dt groups psi t x work out)],
    [qw(unifac_excess_enthalpy rm_activity_unifac_excess_enthalpy groups psi t x work)],
    [qw(unifac_ln_gamma_dn rm_activity_unifac_ln_gamma_dn groups psi t x work out)],
    [   qw(unifac_dortmund_ln_gamma_dt rm_activity_unifac_dortmund_ln_gamma_dt groups psi t x work out)
    ],
    [   qw(unifac_dortmund_excess_enthalpy rm_activity_unifac_dortmund_excess_enthalpy groups psi t x work)
    ],
    [   qw(unifac_dortmund_ln_gamma_dn rm_activity_unifac_dortmund_ln_gamma_dn groups psi t x work out)
    ],
    [qw(unifac_work_len rm_activity_unifac_work_len n g)],
    [qw(unifac_ln_gamma rm_activity_unifac_ln_gamma groups psi t x work out)],
    [qw(unifac_gibbs_excess rm_activity_unifac_gibbs_excess groups psi t x work)],
    [qw(unifac_dortmund_ln_gamma rm_activity_unifac_dortmund_ln_gamma groups psi t x work out)],
    [qw(unifac_dortmund_gibbs_excess rm_activity_unifac_dortmund_gibbs_excess groups psi t x work)],
    [qw(uniquac_ln_gamma rm_activity_uniquac_ln_gamma r q tau t x work out)],
    [qw(uniquac_ln_gamma_dn rm_activity_uniquac_ln_gamma_dn r q tau t x work out)],
    [qw(uniquac_gibbs_excess rm_activity_uniquac_gibbs_excess r q tau t x)],
    [qw(bubble_pressure rm_activity_bubble_pressure psat x ln_gamma y)],
    [qw(dew_pressure rm_activity_dew_pressure psat y ln_gamma work x)],
    [qw(wilson_ln_gamma rm_activity_wilson_ln_gamma lambda t x work out)],
    [qw(wilson_gibbs_excess rm_activity_wilson_gibbs_excess lambda t x)],
    [qw(margules_ln_gamma rm_activity_margules_ln_gamma a12 a21 x1)],
    [qw(margules_gibbs_excess rm_activity_margules_gibbs_excess a12 a21 x1)],
    [qw(van_laar_ln_gamma rm_activity_van_laar_ln_gamma a12 a21 x1)],
    [qw(van_laar_gibbs_excess rm_activity_van_laar_gibbs_excess a12 a21 x1)],
    [qw(margules_ln_gamma_dx rm_activity_margules_ln_gamma_dx a12 a21 x1)],
    [qw(margules_stability rm_activity_margules_stability a12 a21 x1)],
    [qw(van_laar_ln_gamma_dx rm_activity_van_laar_ln_gamma_dx a12 a21 x1)],
    [qw(van_laar_stability rm_activity_van_laar_stability a12 a21 x1)],
    [qw(nrtl_ln_gamma_dn rm_activity_nrtl_ln_gamma_dn tau alpha t x work out)],
    [qw(nrtl_ln_gamma rm_activity_nrtl_ln_gamma tau alpha t x work out)],
    [qw(nrtl_gibbs_excess rm_activity_nrtl_gibbs_excess tau alpha t x)],
    [qw(regular_ln_gamma rm_activity_regular_ln_gamma v delta t x out)],
    [qw(regular_gibbs_excess rm_activity_regular_gibbs_excess v delta t x)],
    [qw(regular_flory_huggins_ln_gamma rm_activity_regular_flory_huggins_ln_gamma v delta t x out)],
    [   qw(regular_flory_huggins_gibbs_excess rm_activity_regular_flory_huggins_gibbs_excess v delta t x)
    ],
    [qw(regular_ln_gamma_dn rm_activity_regular_ln_gamma_dn v delta t x out)],
    [   qw(regular_flory_huggins_ln_gamma_dn rm_activity_regular_flory_huggins_ln_gamma_dn v delta t x out)
    ],
    [qw(wilson_ln_gamma_dt rm_activity_wilson_ln_gamma_dt lambda t x work out)],
    [qw(wilson_excess_enthalpy rm_activity_wilson_excess_enthalpy lambda t x work)],
    [qw(wilson_ln_gamma_dn rm_activity_wilson_ln_gamma_dn lambda t x work out)],
    [qw(nrtl_ln_gamma_dt rm_activity_nrtl_ln_gamma_dt tau alpha t x alpha_dt work out)],
    [qw(nrtl_excess_enthalpy rm_activity_nrtl_excess_enthalpy tau alpha t x alpha_dt work)],
    [qw(uniquac_ln_gamma_dt rm_activity_uniquac_ln_gamma_dt r q tau t x work out)],
    [qw(uniquac_excess_enthalpy rm_activity_uniquac_excess_enthalpy r q tau t x work)],
);

my @electrolyte = (
    [qw(dhll_ln_gamma a z_plus z_minus ionic_strength)],
    [qw(edh_ln_gamma a ba z_plus z_minus ionic_strength)],
    [qw(davies_ln_gamma a z_plus z_minus ionic_strength)],
    [qw(pitzer_ln_gamma a_phi beta0 beta1 c_phi alpha z_m z_x nu_m nu_x molality)],
    [qw(pitzer_osmotic_coefficient a_phi beta0 beta1 c_phi alpha z_m z_x nu_m nu_x molality)],
);

for my $row (@electrolyte) {
    my ( $base, @arguments ) = @{$row};
    for my $f32 ( 0, 1 ) {
        my $name = $base . ( $f32 ? '_f32' : q{} );
        push @EXPORT_OK, $name;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the public binding table.
        my $plain = Math::RiceMath::Activity::FFI::scalar_binding( "rm_activity_$base",
            scalar @arguments, $f32 );
        *{$name}
            = Math::RiceMath::Activity::Uncertain::build( $base, \@arguments, 1, $f32, $plain );
    }
}

for my $row (@functions) {
    my ( $base, $c_name, @arguments ) = @{$row};
    my $family = $base =~ /\A(nrtl|regular)_/xms ? $1 : 'binary';
    my $scalar = $base =~ /(?:gibbs_excess|stability|excess_enthalpy)\z/xms;

    # Keep other precision forms outside this binding addition.
    my $unifac_derivative = $base
        =~ /\Aunifac_(?:(?:dt|dn)_work_len|(?:dortmund_)?(?:ln_gamma_d[tn]|excess_enthalpy))\z/xms;
    for my $f32 ( $unifac_derivative ? (0) : ( 0, 1 ) ) {
        my $name = $base . ( $f32 ? '_f32' : q{} );
        push @EXPORT_OK, $name;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the public binding table.
        if ( $base =~ /\Anrtl_(?:ln_gamma_dt|excess_enthalpy)\z/xms ) {
            *{$name} = Math::RiceMath::Activity::FFI::nrtl_dt( $c_name, $scalar, $f32 );
        }
        elsif ( $base =~ /\A(?:unifac|uniquac|wilson|bubble|dew)/xms ) {
            *{$name} = Math::RiceMath::Activity::FFI::part3( $c_name, $f32 );
        }
        else {
            my $plain   = Math::RiceMath::Activity::FFI::binding( $c_name, $family, $scalar, $f32 );
            my $outputs = $base =~ /(?:gibbs_excess|stability)\z/xms ? 1 : 2;
            if ( $family eq 'binary' ) {
                $plain = Math::RiceMath::Activity::Uncertain::build( $base, \@arguments, $outputs,
                    $f32, $plain );
            }
            *{$name} = $plain;
        }
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Activity - activity coefficients, excess Gibbs energy and phase pressures of liquid mixtures

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Activity qw(margules_ln_gamma van_laar_gibbs_excess margules_stability);
    my $gamma = margules_ln_gamma(1.0, 1.5, 0.4);
    printf "margules ln gamma: %.6f %.6f\n", @{$gamma};
    printf "van Laar gE/RT: %.6f\n", van_laar_gibbs_excess(1.0, 1.5, 0.4);
    printf "margules stability: %.6f\n", margules_stability(1.0, 1.5, 0.4);

This prints C<margules ln gamma: 0.504000 0.144000>, C<van Laar gE/RT: 0.276923> and C<margules stability: 0.472000> on separate lines.

=head1 DESCRIPTION

This module calculates activity coefficients of liquid mixtures. It also calculates excess Gibbs energy, composition derivatives, stability and bubble and dew pressures. It supports Wilson, NRTL, UNIQUAC, original and Dortmund UNIFAC, regular solution, Flory-Huggins, Margules and van Laar models. Supply all model and group parameters. The library has no parameter database. The bindings call the verified Rust core through the C shared library C<ricemath-activity-capi> with L<FFI::Platypus>. There is no second model implementation in Perl. Get prebuilt binaries from L<https://github.com/ricemath/ricemath-activity/releases>. Set C<RICEMATH_ACTIVITY_LIB> to the shared library file when needed.

=head1 INSTALLATION

Use Perl 5.20 or later and L<FFI::Platypus> 2.00 or later. First install the prebuilt C<ricemath-activity-capi> shared library from L<https://github.com/ricemath/ricemath-activity/releases>. Select the archive for your platform. Install the library in a system library path. Or set C<RICEMATH_ACTIVITY_LIB> to its file path. Then install the Perl module:

    cpanm Math::RiceMath::Activity

Linux uses C<libricemath_activity_capi.so>. macOS uses C<libricemath_activity_capi.dylib>. Windows uses C<ricemath_activity_capi.dll> or C<libricemath_activity_capi.dll>.

A missing explicit library file fails immediately. An empty override uses normal discovery. Discovery checks optional C<Alien::RiceMath>, installed C<auto/share/dist/Math-RiceMath-Activity> directories under C<@INC>, optional C<FFI::CheckLib>, library search paths and standard library directories. The checkout's C<target/release> directory is the final fallback. Loading the Perl module alone does not load the native library. The first function call loads it.

=head1 EXPORTS

Nothing is exported by default. Full package names also work. Request names from C<@Math::RiceMath::Activity::EXPORT_OK>, for example C<use Math::RiceMath::Activity qw(margules_ln_gamma margules_ln_gamma_f32);>.

=head1 FUNCTIONS

Native calls can throw the errors in L</ERRORS>. Perl reference or packing errors can occur before native validation. Arrays are array references. Supply the output and scratch arrays where shown. Output lengths are exact. Scratch lengths are minimum lengths. Model scratch entries are doubles. Dew pressure scratch entries use the result precision. Do not use the scratch contents as a result.

Temperature C<t> is in kelvin and must be finite and above zero. Composition arrays contain finite, nonnegative mole amounts. Their sum must be finite and above zero. Functions normalize the amounts. A zero component is allowed. Model compositions have C<n> entries.

Interaction hashes C<lambda>, C<tau> and C<psi> have a positive component count C<n> and optional arrays C<a>, C<b>, C<e>, C<f>. Each array is empty or has C<n*n> finite entries in row order. Diagonal entries are zero. Missing arrays mean zero terms. The temperature form is C<E = ((a + b/t) + e ln(t)) + f t>. Wilson uses C<E = ln Lambda>. NRTL uses C<E = tau>. UNIQUAC uses C<E = ln tau>. UNIFAC uses C<E = ln psi> over main groups.

A C<groups> hash has C<n> components and C<m> main groups. Both counts and the subgroup count C<g> must be positive. Arrays C<r> and C<q> contain positive finite subgroup size and surface values. Their common length is C<g>. C<main> has C<g> zero-based integer main-group indices below C<m>. C<nu> has C<n*g> finite, nonnegative whole counts in row order. Each component must have a group. C<psi-E<gt>{n}> equals C<m>.

For pressure functions, C<ln_gamma> is a code reference. It receives composition and output array references. Fill the output with natural logarithms of activity coefficients. Negative infinity is allowed. Positive infinity and NaN are invalid. The callback runs synchronously. It may call model bindings. Do not retain native pointers. An exception from the callback is caught before C returns. It is then rethrown unchanged. Changing the callback output length throws a Perl exception.

=head2 wilson_ln_gamma

Calculates activity logarithms with the Wilson model.

Call: C<< wilson_ln_gamma($lambda, $t, $x, $work, $out) >>.

Inputs: C<< lambda >> (hash ref; none): The interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets C<< n >>, the number of components. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. C<< work >> (array ref; count of double entries): Spare memory of double numbers. It needs at least C<< n >> entries. C<< out >> (array ref; none): The place for the answers. It must have exactly one entry for each component.

Result: Returns C<out> with one dimensionless activity logarithm per component. Zero means ideal behaviour.

Errors: An input check fails (C<< InvalidInput >> names the input; the order is C<< t >>, C<< x >>, C<< work >>, C<< out >>), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(wilson_ln_gamma);
    my $lambda = { n => 2, a => [ 0, 0.4, -0.2, 0 ] };
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 2 ];
    wilson_ln_gamma( $lambda, 330, $x, [ (0) x 2 ], $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 wilson_ln_gamma_f32

Single precision form of L</wilson_ln_gamma>.

Call: C<< wilson_ln_gamma_f32($lambda, $t, $x, $work, $out) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</wilson_ln_gamma>.

    use Math::RiceMath::Activity qw(wilson_ln_gamma_f32);
    my $lambda = { n => 2, a => [ 0, 0.4, -0.2, 0 ] };
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 2 ];
    wilson_ln_gamma_f32( $lambda, 330, $x, [ (0) x 2 ], $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 wilson_gibbs_excess

Calculates excess Gibbs energy with the Wilson model.

Call: C<< wilson_gibbs_excess($lambda, $t, $x) >>.

Inputs: C<< lambda >> (hash ref; none): The interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets C<< n >>, the number of components. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

Result: Returns dimensionless excess Gibbs energy C<gE/(R*t)> as a Perl number. C<R> is the gas constant.

Errors: An input check fails (C<< InvalidInput >> names the input; the order is C<< t >>, C<< x >>), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(wilson_gibbs_excess);
    my $lambda = { n => 2, a => [ 0, 0.4, -0.2, 0 ] };
    my $x = [ 0.3, 0.7 ];
    printf "%.6f\n", wilson_gibbs_excess( $lambda, 330, $x );

=head2 wilson_gibbs_excess_f32

Single precision form of L</wilson_gibbs_excess>.

Call: C<< wilson_gibbs_excess_f32($lambda, $t, $x) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</wilson_gibbs_excess>.

    use Math::RiceMath::Activity qw(wilson_gibbs_excess_f32);
    my $lambda = { n => 2, a => [ 0, 0.4, -0.2, 0 ] };
    my $x = [ 0.3, 0.7 ];
    printf "%.6f\n", wilson_gibbs_excess_f32( $lambda, 330, $x );

=head2 nrtl_ln_gamma

Calculates activity logarithms with the NRTL model.

Call: C<< nrtl_ln_gamma($tau, $alpha, $t, $x, $work, $out) >>.

Inputs: C<< tau >> (hash ref; none): The interaction table. For NRTL, each entry is the number C<< tau >>, with no unit. Its size sets C<< n >>. C<< alpha >> (array ref; none): The non-randomness numbers, C<< n * n >> entries, row by row. Each must be finite and at least 0. No unit. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. C<< work >> (array ref; count of double entries): Spare memory of double numbers. It needs at least C<< 2 * n >> entries. C<< out >> (array ref; none): The place for the answers. It must have exactly one entry for each component.

Result: Returns C<out> with one dimensionless activity logarithm per component. Zero means ideal behaviour.

Errors: An input check fails (C<< InvalidInput >> names the input; the order is C<< alpha >>, C<< t >>, C<< x >>, C<< work >>, C<< out >>), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(nrtl_ln_gamma);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $alpha = [ 0, 0.3, 0.3, 0 ];
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 2 ];
    nrtl_ln_gamma( $tau, $alpha, 330, $x, [ (0) x 4 ], $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 nrtl_ln_gamma_f32

Single precision form of L</nrtl_ln_gamma>.

Call: C<< nrtl_ln_gamma_f32($tau, $alpha, $t, $x, $work, $out) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</nrtl_ln_gamma>.

    use Math::RiceMath::Activity qw(nrtl_ln_gamma_f32);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $alpha = [ 0, 0.3, 0.3, 0 ];
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 2 ];
    nrtl_ln_gamma_f32( $tau, $alpha, 330, $x, [ (0) x 4 ], $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 nrtl_ln_gamma_dn

Tells you how the activity numbers change when you add more of one component, with the NRTL model.

Call: C<< nrtl_ln_gamma_dn($tau, $alpha, $t, $x, $work, $out) >>.

Inputs: C<< tau >> (hash ref; none): The interaction table. For NRTL, each entry is the number C<< tau >>, with no unit. Its size sets C<< n >>. C<< alpha >> (array ref; none): The non-randomness numbers, C<< n * n >> entries, row by row. Each must be finite and at least 0. No unit. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. C<< work >> (array ref; count of double entries): Spare memory of double numbers. It needs at least C<< 2 * n >> entries. C<< out >> (array ref; none): The place for the answers. It must have exactly C<< n * n >> entries.

Result: It returns the C<< out >> array reference. C<< n * n >> numbers in C<< out >>, row by row. Entry C<< i * n + k >> is the total amount times the change of C<< ln gamma >> of component C<< i >> when you add component C<< k >>. They have no unit.

Errors: An input check fails (C<< InvalidInput >> names the input; the order is C<< alpha >>, C<< t >>, C<< x >>, C<< work >>, C<< out >>), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(nrtl_ln_gamma_dn);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $alpha = [ 0, 0.3, 0.3, 0 ];
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 4 ];
    nrtl_ln_gamma_dn( $tau, $alpha, 330, $x, [ (0) x 4 ], $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 nrtl_ln_gamma_dn_f32

Single precision form of L</nrtl_ln_gamma_dn>.

Call: C<< nrtl_ln_gamma_dn_f32($tau, $alpha, $t, $x, $work, $out) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</nrtl_ln_gamma_dn>.

    use Math::RiceMath::Activity qw(nrtl_ln_gamma_dn_f32);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $alpha = [ 0, 0.3, 0.3, 0 ];
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 4 ];
    nrtl_ln_gamma_dn_f32( $tau, $alpha, 330, $x, [ (0) x 4 ], $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 nrtl_gibbs_excess

Calculates excess Gibbs energy with the NRTL model.

Call: C<< nrtl_gibbs_excess($tau, $alpha, $t, $x) >>.

Inputs: C<< tau >> (hash ref; none): The interaction table. For NRTL, each entry is the number C<< tau >>, with no unit. Its size sets C<< n >>. C<< alpha >> (array ref; none): The non-randomness numbers, C<< n * n >> entries, row by row. Each must be finite and at least 0. No unit. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

Result: Returns dimensionless excess Gibbs energy C<gE/(R*t)> as a Perl number. C<R> is the gas constant.

Errors: An input check fails (C<< InvalidInput >> names the input; the order is C<< alpha >>, C<< t >>, C<< x >>), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(nrtl_gibbs_excess);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $alpha = [ 0, 0.3, 0.3, 0 ];
    my $x = [ 0.3, 0.7 ];
    printf "%.6f\n", nrtl_gibbs_excess( $tau, $alpha, 330, $x );

=head2 nrtl_gibbs_excess_f32

Single precision form of L</nrtl_gibbs_excess>.

Call: C<< nrtl_gibbs_excess_f32($tau, $alpha, $t, $x) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</nrtl_gibbs_excess>.

    use Math::RiceMath::Activity qw(nrtl_gibbs_excess_f32);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $alpha = [ 0, 0.3, 0.3, 0 ];
    my $x = [ 0.3, 0.7 ];
    printf "%.6f\n", nrtl_gibbs_excess_f32( $tau, $alpha, 330, $x );

=head2 uniquac_ln_gamma

Tells you how far each liquid in a mixture is from ideal behaviour, when the molecules differ in size and shape.

Call: C<< uniquac_ln_gamma($r, $q, $tau, $t, $x, $work, $out) >>.

Inputs: C<< r >> (array ref; none): The size number of each component. Each must be finite and above 0. No unit. C<< q >> (array ref; none): The surface number of each component. The same length as C<< r >>. Each must be finite and above 0. No unit. C<< tau >> (hash ref; none): The interaction table. For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets C<< n >>. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. C<< work >> (array ref; count of double entries): Spare memory of double numbers. It needs at least C<< n >> entries. C<< out >> (array ref; none): The place for the answers. It must have exactly one entry for each component.

Result: Returns C<out> with one dimensionless activity logarithm per component. Zero means ideal behaviour.

Errors: An input check fails (C<< InvalidInput >> names the input; the order is C<< r >>, C<< q >>, C<< t >>, C<< x >>, C<< work >>, C<< out >>), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(uniquac_ln_gamma);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $r = [ 1.2, 0.9 ];
    my $q = [ 1.1, 0.8 ];
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 2 ];
    uniquac_ln_gamma( $r, $q, $tau, 330, $x, [ (0) x 2 ], $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 uniquac_ln_gamma_f32

Single precision form of L</uniquac_ln_gamma>.

Call: C<< uniquac_ln_gamma_f32($r, $q, $tau, $t, $x, $work, $out) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</uniquac_ln_gamma>.

    use Math::RiceMath::Activity qw(uniquac_ln_gamma_f32);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $r = [ 1.2, 0.9 ];
    my $q = [ 1.1, 0.8 ];
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 2 ];
    uniquac_ln_gamma_f32( $r, $q, $tau, 330, $x, [ (0) x 2 ], $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 uniquac_ln_gamma_dn

Tells you how the activity numbers change when you add more of one component, with the UNIQUAC model.

Call: C<< uniquac_ln_gamma_dn($r, $q, $tau, $t, $x, $work, $out) >>.

Inputs: C<< r >> (array ref; none): The size number of each component. Each must be finite and above 0. No unit. C<< q >> (array ref; none): The surface number of each component. The same length as C<< r >>. Each must be finite and above 0. No unit. C<< tau >> (hash ref; none): The interaction table. For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets C<< n >>. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. C<< work >> (array ref; count of double entries): Spare memory of double numbers. It needs at least C<< n >> entries. C<< out >> (array ref; none): The place for the answers. It must have exactly C<< n * n >> entries.

Result: It returns the C<< out >> array reference. C<< n * n >> numbers in C<< out >>, row by row. Entry C<< i * n + k >> is the total amount times the change of C<< ln gamma >> of component C<< i >> when you add component C<< k >>. They have no unit.

Errors: An input check fails (C<< InvalidInput >> names the input; the order is C<< r >>, C<< q >>, C<< t >>, C<< x >>, C<< work >>, C<< out >>), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(uniquac_ln_gamma_dn);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $r = [ 1.2, 0.9 ];
    my $q = [ 1.1, 0.8 ];
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 4 ];
    uniquac_ln_gamma_dn( $r, $q, $tau, 330, $x, [ (0) x 2 ], $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 uniquac_ln_gamma_dn_f32

Single precision form of L</uniquac_ln_gamma_dn>.

Call: C<< uniquac_ln_gamma_dn_f32($r, $q, $tau, $t, $x, $work, $out) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</uniquac_ln_gamma_dn>.

    use Math::RiceMath::Activity qw(uniquac_ln_gamma_dn_f32);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $r = [ 1.2, 0.9 ];
    my $q = [ 1.1, 0.8 ];
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 4 ];
    uniquac_ln_gamma_dn_f32( $r, $q, $tau, 330, $x, [ (0) x 2 ], $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 uniquac_gibbs_excess

Tells you the extra energy of a whole mixture compared with an ideal one, with UNIQUAC.

Call: C<< uniquac_gibbs_excess($r, $q, $tau, $t, $x) >>.

Inputs: C<< r >> (array ref; none): The size number of each component. Each must be finite and above 0. No unit. C<< q >> (array ref; none): The surface number of each component. The same length as C<< r >>. Each must be finite and above 0. No unit. C<< tau >> (hash ref; none): The interaction table. For UNIQUAC, each entry is the natural logarithm of the UNIQUAC number. Its size sets C<< n >>. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

Result: Returns dimensionless excess Gibbs energy C<gE/(R*t)> as a Perl number. C<R> is the gas constant.

Errors: An input check fails (C<< InvalidInput >> names the input; the order is C<< r >>, C<< q >>, C<< t >>, C<< x >>), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(uniquac_gibbs_excess);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $r = [ 1.2, 0.9 ];
    my $q = [ 1.1, 0.8 ];
    my $x = [ 0.3, 0.7 ];
    printf "%.6f\n", uniquac_gibbs_excess( $r, $q, $tau, 330, $x );

=head2 uniquac_gibbs_excess_f32

Single precision form of L</uniquac_gibbs_excess>.

Call: C<< uniquac_gibbs_excess_f32($r, $q, $tau, $t, $x) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</uniquac_gibbs_excess>.

    use Math::RiceMath::Activity qw(uniquac_gibbs_excess_f32);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $r = [ 1.2, 0.9 ];
    my $q = [ 1.1, 0.8 ];
    my $x = [ 0.3, 0.7 ];
    printf "%.6f\n", uniquac_gibbs_excess_f32( $r, $q, $tau, 330, $x );

=head2 unifac_work_len

Tells you how long the work slice must be for the original UNIFAC functions.

Call: C<< unifac_work_len($n, $g) >>.

Inputs: C<< n >> (integer; none): The number of components. C<< g >> (integer; none): The number of subgroups.

Result: It returns a number. The length C<< 3 * g + n >>, a whole number of double entries.

Errors: It does not fail.

    use Math::RiceMath::Activity qw(unifac_work_len);
    my $length = unifac_work_len(2, 3);
    print "$length\n";

=head2 unifac_work_len_f32

Single precision form of L</unifac_work_len>.

Call: C<< unifac_work_len_f32($n, $g) >>. It returns the same integer. It uses the same native function. Input domains, return structure and errors are as documented for L</unifac_work_len>.

    use Math::RiceMath::Activity qw(unifac_work_len_f32);
    my $length = unifac_work_len_f32(2, 3);
    print "$length\n";

=head2 unifac_ln_gamma

Calculates activity logarithms with the original UNIFAC model.

Call: C<< unifac_ln_gamma($groups, $psi, $t, $x, $work, $out) >>.

Inputs: C<< groups >> (hash ref; none): The groups of the mixture, from a hash with C<< n >>, C<< m >>, C<< r >>, C<< q >>, C<< main >>, C<< nu >>. C<< psi >> (hash ref; none): The interaction table over the main groups. Its size must equal C<< m >> of the groups hash. Each entry is the natural logarithm of the UNIFAC number. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. C<< work >> (array ref; count of double entries): Spare memory of double numbers. It needs at least C<< unifac_work_len(n, g) >> entries. C<< out >> (array ref; none): The place for the answers. It must have exactly one entry for each component.

Result: Returns C<out> with one dimensionless activity logarithm per component. Zero means ideal behaviour.

Errors: An input check fails (C<< InvalidInput >> names the input; the order is C<< psi >>, C<< t >>, C<< x >>, C<< work >>, C<< out >>), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(unifac_ln_gamma);
    my $groups = {
        n    => 2,
        m    => 2,
        r    => [ 1.0, 0.8, 0.6 ],
        q    => [ 1.1, 0.9, 0.7 ],
        main => [ 0, 0, 1 ],
        nu   => [ 1, 1, 0, 0, 1, 2 ],
    };
    my $psi = { n => 2, a => [ 0, -0.2, 0.3, 0 ] };
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 2 ];
    unifac_ln_gamma( $groups, $psi, 330, $x, [ (0) x 11 ], $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 unifac_ln_gamma_f32

Single precision form of L</unifac_ln_gamma>.

Call: C<< unifac_ln_gamma_f32($groups, $psi, $t, $x, $work, $out) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</unifac_ln_gamma>.

    use Math::RiceMath::Activity qw(unifac_ln_gamma_f32);
    my $groups = {
        n    => 2,
        m    => 2,
        r    => [ 1.0, 0.8, 0.6 ],
        q    => [ 1.1, 0.9, 0.7 ],
        main => [ 0, 0, 1 ],
        nu   => [ 1, 1, 0, 0, 1, 2 ],
    };
    my $psi = { n => 2, a => [ 0, -0.2, 0.3, 0 ] };
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 2 ];
    unifac_ln_gamma_f32( $groups, $psi, 330, $x, [ (0) x 11 ], $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 unifac_gibbs_excess

Calculates excess Gibbs energy with the original UNIFAC model.

Call: C<< unifac_gibbs_excess($groups, $psi, $t, $x, $work) >>.

Inputs: C<< groups >> (hash ref; none): The groups of the mixture, from a hash with C<< n >>, C<< m >>, C<< r >>, C<< q >>, C<< main >>, C<< nu >>. C<< psi >> (hash ref; none): The interaction table over the main groups. Its size must equal C<< m >> of the groups hash. Each entry is the natural logarithm of the UNIFAC number. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. C<< work >> (array ref; count of double entries): Spare memory of double numbers. It needs at least C<< unifac_work_len(n, g) >> entries.

Result: Returns dimensionless excess Gibbs energy C<gE/(R*t)> as a Perl number. C<R> is the gas constant.

Errors: An input check fails (C<< InvalidInput >> names the input; the order is C<< psi >>, C<< t >>, C<< x >>, C<< work >>), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(unifac_gibbs_excess);
    my $groups = {
        n    => 2,
        m    => 2,
        r    => [ 1.0, 0.8, 0.6 ],
        q    => [ 1.1, 0.9, 0.7 ],
        main => [ 0, 0, 1 ],
        nu   => [ 1, 1, 0, 0, 1, 2 ],
    };
    my $psi = { n => 2, a => [ 0, -0.2, 0.3, 0 ] };
    my $x = [ 0.3, 0.7 ];
    printf "%.6f\n", unifac_gibbs_excess( $groups, $psi, 330, $x, [ (0) x 11 ] );

=head2 unifac_gibbs_excess_f32

Single precision form of L</unifac_gibbs_excess>.

Call: C<< unifac_gibbs_excess_f32($groups, $psi, $t, $x, $work) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</unifac_gibbs_excess>.

    use Math::RiceMath::Activity qw(unifac_gibbs_excess_f32);
    my $groups = {
        n    => 2,
        m    => 2,
        r    => [ 1.0, 0.8, 0.6 ],
        q    => [ 1.1, 0.9, 0.7 ],
        main => [ 0, 0, 1 ],
        nu   => [ 1, 1, 0, 0, 1, 2 ],
    };
    my $psi = { n => 2, a => [ 0, -0.2, 0.3, 0 ] };
    my $x = [ 0.3, 0.7 ];
    printf "%.6f\n", unifac_gibbs_excess_f32( $groups, $psi, 330, $x, [ (0) x 11 ] );

=head2 unifac_dortmund_ln_gamma

Calculates activity logarithms with the Dortmund UNIFAC model.

Call: C<< unifac_dortmund_ln_gamma($groups, $psi, $t, $x, $work, $out) >>.

Inputs: C<< groups >> (hash ref; none): The groups of the mixture, from a hash with C<< n >>, C<< m >>, C<< r >>, C<< q >>, C<< main >>, C<< nu >>. C<< psi >> (hash ref; none): The interaction table over the main groups. Its size must equal C<< m >> of the groups hash. Each entry is the natural logarithm of the UNIFAC number. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. C<< work >> (array ref; count of double entries): Spare memory of double numbers. It needs at least C<< unifac_work_len(n, g) >> entries. C<< out >> (array ref; none): The place for the answers. It must have exactly one entry for each component.

Result: Returns C<out> with one dimensionless activity logarithm per component. Zero means ideal behaviour.

Errors: An input check fails (C<< InvalidInput >> names the input; the order is C<< psi >>, C<< t >>, C<< x >>, C<< work >>, C<< out >>), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(unifac_dortmund_ln_gamma);
    my $groups = {
        n    => 2,
        m    => 2,
        r    => [ 1.0, 0.8, 0.6 ],
        q    => [ 1.1, 0.9, 0.7 ],
        main => [ 0, 0, 1 ],
        nu   => [ 1, 1, 0, 0, 1, 2 ],
    };
    my $psi = { n => 2, a => [ 0, -0.2, 0.3, 0 ] };
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 2 ];
    unifac_dortmund_ln_gamma( $groups, $psi, 330, $x, [ (0) x 11 ], $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 unifac_dortmund_ln_gamma_f32

Single precision form of L</unifac_dortmund_ln_gamma>.

Call: C<< unifac_dortmund_ln_gamma_f32($groups, $psi, $t, $x, $work, $out) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</unifac_dortmund_ln_gamma>.

    use Math::RiceMath::Activity qw(unifac_dortmund_ln_gamma_f32);
    my $groups = {
        n    => 2,
        m    => 2,
        r    => [ 1.0, 0.8, 0.6 ],
        q    => [ 1.1, 0.9, 0.7 ],
        main => [ 0, 0, 1 ],
        nu   => [ 1, 1, 0, 0, 1, 2 ],
    };
    my $psi = { n => 2, a => [ 0, -0.2, 0.3, 0 ] };
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 2 ];
    unifac_dortmund_ln_gamma_f32( $groups, $psi, 330, $x, [ (0) x 11 ], $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 unifac_dortmund_gibbs_excess

Calculates excess Gibbs energy with the Dortmund UNIFAC model.

Call: C<< unifac_dortmund_gibbs_excess($groups, $psi, $t, $x, $work) >>.

Inputs: C<< groups >> (hash ref; none): The groups of the mixture, from a hash with C<< n >>, C<< m >>, C<< r >>, C<< q >>, C<< main >>, C<< nu >>. C<< psi >> (hash ref; none): The interaction table over the main groups. Its size must equal C<< m >> of the groups hash. Each entry is the natural logarithm of the UNIFAC number. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. C<< work >> (array ref; count of double entries): Spare memory of double numbers. It needs at least C<< unifac_work_len(n, g) >> entries.

Result: Returns dimensionless excess Gibbs energy C<gE/(R*t)> as a Perl number. C<R> is the gas constant.

Errors: An input check fails (C<< InvalidInput >> names the input; the order is C<< psi >>, C<< t >>, C<< x >>, C<< work >>), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(unifac_dortmund_gibbs_excess);
    my $groups = {
        n    => 2,
        m    => 2,
        r    => [ 1.0, 0.8, 0.6 ],
        q    => [ 1.1, 0.9, 0.7 ],
        main => [ 0, 0, 1 ],
        nu   => [ 1, 1, 0, 0, 1, 2 ],
    };
    my $psi = { n => 2, a => [ 0, -0.2, 0.3, 0 ] };
    my $x = [ 0.3, 0.7 ];
    printf "%.6f\n", unifac_dortmund_gibbs_excess( $groups, $psi, 330, $x, [ (0) x 11 ] );

=head2 unifac_dortmund_gibbs_excess_f32

Single precision form of L</unifac_dortmund_gibbs_excess>.

Call: C<< unifac_dortmund_gibbs_excess_f32($groups, $psi, $t, $x, $work) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</unifac_dortmund_gibbs_excess>.

    use Math::RiceMath::Activity qw(unifac_dortmund_gibbs_excess_f32);
    my $groups = {
        n    => 2,
        m    => 2,
        r    => [ 1.0, 0.8, 0.6 ],
        q    => [ 1.1, 0.9, 0.7 ],
        main => [ 0, 0, 1 ],
        nu   => [ 1, 1, 0, 0, 1, 2 ],
    };
    my $psi = { n => 2, a => [ 0, -0.2, 0.3, 0 ] };
    my $x = [ 0.3, 0.7 ];
    printf "%.6f\n", unifac_dortmund_gibbs_excess_f32( $groups, $psi, 330, $x, [ (0) x 11 ] );

=head2 regular_ln_gamma

Calculates activity logarithms with the regular solution model.

Call: C<< regular_ln_gamma($v, $delta, $t, $x, $out) >>.

Inputs: C<< v >> (array ref; m^3/mol): The molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0. C<< delta >> (array ref; Pa^(1/2)): The solubility parameter of each component in Pa^(1/2). The same length as C<< v >>. Each must be finite and at least 0. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. C<< out >> (array ref; none): The place for the answers. It must have exactly one entry for each component.

Result: Returns C<out> with one dimensionless activity logarithm per component. Zero means ideal behaviour.

Errors: An input check fails (C<< InvalidInput >> names the input; the order is C<< v >>, C<< delta >>, C<< t >>, C<< x >>, C<< out >>), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(regular_ln_gamma);
    my $v = [ 5.8e-5, 1.8e-5 ];
    my $delta = [ 1.5e4, 2.3e4 ];
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 2 ];
    regular_ln_gamma( $v, $delta, 300, $x, $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 regular_ln_gamma_f32

Single precision form of L</regular_ln_gamma>.

Call: C<< regular_ln_gamma_f32($v, $delta, $t, $x, $out) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</regular_ln_gamma>.

    use Math::RiceMath::Activity qw(regular_ln_gamma_f32);
    my $v = [ 5.8e-5, 1.8e-5 ];
    my $delta = [ 1.5e4, 2.3e4 ];
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 2 ];
    regular_ln_gamma_f32( $v, $delta, 300, $x, $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 regular_ln_gamma_dn

Tells you how the activity numbers change when you add more of one component, with the regular solution model.

Call: C<< regular_ln_gamma_dn($v, $delta, $t, $x, $out) >>.

Inputs: C<< v >> (array ref; m^3/mol): The molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0. C<< delta >> (array ref; Pa^(1/2)): The solubility parameter of each component in Pa^(1/2). The same length as C<< v >>. Each must be finite and at least 0. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. C<< out >> (array ref; none): The place for the answers. It must have exactly C<< n * n >> entries.

Result: It returns the C<< out >> array reference. C<< n * n >> numbers in C<< out >>, row by row. Entry C<< i * n + k >> is the total amount times the change of C<< ln gamma >> of component C<< i >> when you add component C<< k >>. They have no unit.

Errors: An input check fails (C<< InvalidInput >> names the input; the order is C<< v >>, C<< delta >>, C<< t >>, C<< x >>, C<< out >>), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(regular_ln_gamma_dn);
    my $v = [ 5.8e-5, 1.8e-5 ];
    my $delta = [ 1.5e4, 2.3e4 ];
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 4 ];
    regular_ln_gamma_dn( $v, $delta, 300, $x, $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 regular_ln_gamma_dn_f32

Single precision form of L</regular_ln_gamma_dn>.

Call: C<< regular_ln_gamma_dn_f32($v, $delta, $t, $x, $out) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</regular_ln_gamma_dn>.

    use Math::RiceMath::Activity qw(regular_ln_gamma_dn_f32);
    my $v = [ 5.8e-5, 1.8e-5 ];
    my $delta = [ 1.5e4, 2.3e4 ];
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 4 ];
    regular_ln_gamma_dn_f32( $v, $delta, 300, $x, $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 regular_gibbs_excess

Calculates excess Gibbs energy with the regular solution model.

Call: C<< regular_gibbs_excess($v, $delta, $t, $x) >>.

Inputs: C<< v >> (array ref; m^3/mol): The molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0. C<< delta >> (array ref; Pa^(1/2)): The solubility parameter of each component in Pa^(1/2). The same length as C<< v >>. Each must be finite and at least 0. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

Result: Returns dimensionless excess Gibbs energy C<gE/(R*t)> as a Perl number. C<R> is the gas constant.

Errors: An input check fails (C<< InvalidInput >> names the input; the order is C<< v >>, C<< delta >>, C<< t >>, C<< x >>), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(regular_gibbs_excess);
    my $v = [ 5.8e-5, 1.8e-5 ];
    my $delta = [ 1.5e4, 2.3e4 ];
    my $x = [ 0.3, 0.7 ];
    printf "%.6f\n", regular_gibbs_excess( $v, $delta, 300, $x );

=head2 regular_gibbs_excess_f32

Single precision form of L</regular_gibbs_excess>.

Call: C<< regular_gibbs_excess_f32($v, $delta, $t, $x) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</regular_gibbs_excess>.

    use Math::RiceMath::Activity qw(regular_gibbs_excess_f32);
    my $v = [ 5.8e-5, 1.8e-5 ];
    my $delta = [ 1.5e4, 2.3e4 ];
    my $x = [ 0.3, 0.7 ];
    printf "%.6f\n", regular_gibbs_excess_f32( $v, $delta, 300, $x );

=head2 regular_flory_huggins_ln_gamma

Calculates activity logarithms with the regular solution model with the Flory-Huggins size term.

Call: C<< regular_flory_huggins_ln_gamma($v, $delta, $t, $x, $out) >>.

Inputs: C<< v >> (array ref; m^3/mol): The molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0. C<< delta >> (array ref; Pa^(1/2)): The solubility parameter of each component in Pa^(1/2). The same length as C<< v >>. Each must be finite and at least 0. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. C<< out >> (array ref; none): The place for the answers. It must have exactly one entry for each component.

Result: Returns C<out> with one dimensionless activity logarithm per component. Zero means ideal behaviour.

Errors: An input check fails (C<< InvalidInput >> names the input; the order is C<< v >>, C<< delta >>, C<< t >>, C<< x >>, C<< out >>), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(regular_flory_huggins_ln_gamma);
    my $v = [ 5.8e-5, 1.8e-5 ];
    my $delta = [ 1.5e4, 2.3e4 ];
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 2 ];
    regular_flory_huggins_ln_gamma( $v, $delta, 300, $x, $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 regular_flory_huggins_ln_gamma_f32

Single precision form of L</regular_flory_huggins_ln_gamma>.

Call: C<< regular_flory_huggins_ln_gamma_f32($v, $delta, $t, $x, $out) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</regular_flory_huggins_ln_gamma>.

    use Math::RiceMath::Activity qw(regular_flory_huggins_ln_gamma_f32);
    my $v = [ 5.8e-5, 1.8e-5 ];
    my $delta = [ 1.5e4, 2.3e4 ];
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 2 ];
    regular_flory_huggins_ln_gamma_f32( $v, $delta, 300, $x, $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 regular_flory_huggins_ln_gamma_dn

Tells you how the activity numbers change when you add more of one component, with the regular solution model and the Flory-Huggins term.

Call: C<< regular_flory_huggins_ln_gamma_dn($v, $delta, $t, $x, $out) >>.

Inputs: C<< v >> (array ref; m^3/mol): The molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0. C<< delta >> (array ref; Pa^(1/2)): The solubility parameter of each component in Pa^(1/2). The same length as C<< v >>. Each must be finite and at least 0. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed. C<< out >> (array ref; none): The place for the answers. It must have exactly C<< n * n >> entries.

Result: It returns the C<< out >> array reference. C<< n * n >> numbers in C<< out >>, row by row. Entry C<< i * n + k >> is the total amount times the change of C<< ln gamma >> of component C<< i >> when you add component C<< k >>. They have no unit.

Errors: An input check fails (C<< InvalidInput >> names the input; the order is C<< v >>, C<< delta >>, C<< t >>, C<< x >>, C<< out >>), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(regular_flory_huggins_ln_gamma_dn);
    my $v = [ 5.8e-5, 1.8e-5 ];
    my $delta = [ 1.5e4, 2.3e4 ];
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 4 ];
    regular_flory_huggins_ln_gamma_dn( $v, $delta, 300, $x, $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 regular_flory_huggins_ln_gamma_dn_f32

Single precision form of L</regular_flory_huggins_ln_gamma_dn>.

Call: C<< regular_flory_huggins_ln_gamma_dn_f32($v, $delta, $t, $x, $out) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</regular_flory_huggins_ln_gamma_dn>.

    use Math::RiceMath::Activity qw(regular_flory_huggins_ln_gamma_dn_f32);
    my $v = [ 5.8e-5, 1.8e-5 ];
    my $delta = [ 1.5e4, 2.3e4 ];
    my $x = [ 0.3, 0.7 ];
    my $out = [ (0) x 4 ];
    regular_flory_huggins_ln_gamma_dn_f32( $v, $delta, 300, $x, $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 regular_flory_huggins_gibbs_excess

Calculates excess Gibbs energy with the regular solution model with the Flory-Huggins size term.

Call: C<< regular_flory_huggins_gibbs_excess($v, $delta, $t, $x) >>.

Inputs: C<< v >> (array ref; m^3/mol): The molar volume of each component in cubic metres per mole (m^3/mol). At least one entry. Each must be finite and above 0. C<< delta >> (array ref; Pa^(1/2)): The solubility parameter of each component in Pa^(1/2). The same length as C<< v >>. Each must be finite and at least 0. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component, in moles or in one other amount unit. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. Zero is allowed.

Result: Returns dimensionless excess Gibbs energy C<gE/(R*t)> as a Perl number. C<R> is the gas constant.

Errors: An input check fails (C<< InvalidInput >> names the input; the order is C<< v >>, C<< delta >>, C<< t >>, C<< x >>), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(regular_flory_huggins_gibbs_excess);
    my $v = [ 5.8e-5, 1.8e-5 ];
    my $delta = [ 1.5e4, 2.3e4 ];
    my $x = [ 0.3, 0.7 ];
    printf "%.6f\n", regular_flory_huggins_gibbs_excess( $v, $delta, 300, $x );

=head2 regular_flory_huggins_gibbs_excess_f32

Single precision form of L</regular_flory_huggins_gibbs_excess>.

Call: C<< regular_flory_huggins_gibbs_excess_f32($v, $delta, $t, $x) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</regular_flory_huggins_gibbs_excess>.

    use Math::RiceMath::Activity qw(regular_flory_huggins_gibbs_excess_f32);
    my $v = [ 5.8e-5, 1.8e-5 ];
    my $delta = [ 1.5e4, 2.3e4 ];
    my $x = [ 0.3, 0.7 ];
    printf "%.6f\n", regular_flory_huggins_gibbs_excess_f32( $v, $delta, 300, $x );

=head2 margules_ln_gamma

Tells you how far each of two liquids is from ideal behaviour, with the Margules equation.

Call: C<< margules_ln_gamma($a12, $a21, $x1) >>.

Inputs: C<< a12 >> (number; none): The first parameter. It must be finite. C<< a21 >> (number; none): The second parameter. It must be finite. C<< x1 >> (number; mole fraction): The mole fraction of component 1. A finite number from 0 to 1, both included.

Result: It returns an array reference with two numbers. An array of two numbers: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.

Errors: C<< a12 >>, C<< a21 >> or C<< x1 >> is not finite, or C<< x1 >> is outside 0 to 1 (C<< InvalidInput >>). Or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(margules_ln_gamma);
    my $r = margules_ln_gamma( 1.0, 1.5, 0.4 );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$r} ), "\n";

=head2 margules_ln_gamma_f32

Single precision form of L</margules_ln_gamma>.

Call: C<< margules_ln_gamma_f32($a12, $a21, $x1) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</margules_ln_gamma>.

    use Math::RiceMath::Activity qw(margules_ln_gamma_f32);
    my $r = margules_ln_gamma_f32( 1.0, 1.5, 0.4 );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$r} ), "\n";

=head2 margules_ln_gamma_dx

Tells you how the activity numbers of two liquids change when the share of component 1 changes, with the Margules equation.

Call: C<< margules_ln_gamma_dx($a12, $a21, $x1) >>.

Inputs: C<< a12 >> (number; none): The first parameter. It must be finite. C<< a21 >> (number; none): The second parameter. It must be finite. C<< x1 >> (number; mole fraction): The mole fraction of component 1. A finite number from 0 to 1, both included.

Result: It returns an array reference with two numbers. Two numbers: the change of C<< ln gamma >> of component 1 and of component 2 when the share of component 1 changes. They have no unit.

Errors: C<< a12 >>, C<< a21 >> or C<< x1 >> is not finite, or C<< x1 >> is outside 0 to 1 (C<< InvalidInput >>). Or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(margules_ln_gamma_dx);
    my $r = margules_ln_gamma_dx( 1.0, 1.5, 0.4 );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$r} ), "\n";

=head2 margules_ln_gamma_dx_f32

Single precision form of L</margules_ln_gamma_dx>.

Call: C<< margules_ln_gamma_dx_f32($a12, $a21, $x1) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</margules_ln_gamma_dx>.

    use Math::RiceMath::Activity qw(margules_ln_gamma_dx_f32);
    my $r = margules_ln_gamma_dx_f32( 1.0, 1.5, 0.4 );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$r} ), "\n";

=head2 margules_gibbs_excess

Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Margules equation.

Call: C<< margules_gibbs_excess($a12, $a21, $x1) >>.

Inputs: C<< a12 >> (number; none): The first parameter. It must be finite. C<< a21 >> (number; none): The second parameter. It must be finite. C<< x1 >> (number; mole fraction): The mole fraction of component 1. A finite number from 0 to 1, both included.

Result: Returns dimensionless excess Gibbs energy C<gE/(R*t)> as a Perl number. C<R> is the gas constant.

Errors: C<< a12 >>, C<< a21 >> or C<< x1 >> is not finite, or C<< x1 >> is outside 0 to 1 (C<< InvalidInput >>). Or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(margules_gibbs_excess);
    printf "%.6f\n", margules_gibbs_excess( 1.0, 1.5, 0.4 );

=head2 margules_gibbs_excess_f32

Single precision form of L</margules_gibbs_excess>.

Call: C<< margules_gibbs_excess_f32($a12, $a21, $x1) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</margules_gibbs_excess>.

    use Math::RiceMath::Activity qw(margules_gibbs_excess_f32);
    printf "%.6f\n", margules_gibbs_excess_f32( 1.0, 1.5, 0.4 );

=head2 margules_stability

Tells you if a two-component mixture is stable, with the Margules equation.

Call: C<< margules_stability($a12, $a21, $x1) >>.

Inputs: C<< a12 >> (number; none): The first parameter. It must be finite. C<< a21 >> (number; none): The second parameter. It must be finite. C<< x1 >> (number; mole fraction): The mole fraction of component 1. A finite number from 0 to 1, both included.

Result: It returns a number. One number C<< D >>, with no unit. C<< D = 1 + x1 * d(ln gamma 1)/d(x1) >>. A value below 0 means that the mixture is not stable (it is inside the spinodal).

Errors: C<< a12 >>, C<< a21 >> or C<< x1 >> is not finite, or C<< x1 >> is outside 0 to 1 (C<< InvalidInput >>). Or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(margules_stability);
    printf "%.6f\n", margules_stability( 1.0, 1.5, 0.4 );

=head2 margules_stability_f32

Single precision form of L</margules_stability>.

Call: C<< margules_stability_f32($a12, $a21, $x1) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</margules_stability>.

    use Math::RiceMath::Activity qw(margules_stability_f32);
    printf "%.6f\n", margules_stability_f32( 1.0, 1.5, 0.4 );

=head2 van_laar_ln_gamma

Tells you how far each of two liquids is from ideal behaviour, with the Van Laar equation.

Call: C<< van_laar_ln_gamma($a12, $a21, $x1) >>.

Inputs: C<< a12 >> (number; none): The first parameter. It must be finite. C<< a21 >> (number; none): The second parameter. It must be finite. C<< x1 >> (number; mole fraction): The mole fraction of component 1. A finite number from 0 to 1, both included.

Result: It returns an array reference with two numbers. An array of two numbers: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.

Errors: C<< a12 >>, C<< a21 >> or C<< x1 >> is not finite, or C<< x1 >> is outside 0 to 1 (C<< InvalidInput >>). Van Laar also needs C<< a12 >> and C<< a21 >> to be both 0, or both above 0, or both below 0. Or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(van_laar_ln_gamma);
    my $r = van_laar_ln_gamma( 1.0, 1.5, 0.4 );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$r} ), "\n";

=head2 van_laar_ln_gamma_f32

Single precision form of L</van_laar_ln_gamma>.

Call: C<< van_laar_ln_gamma_f32($a12, $a21, $x1) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</van_laar_ln_gamma>.

    use Math::RiceMath::Activity qw(van_laar_ln_gamma_f32);
    my $r = van_laar_ln_gamma_f32( 1.0, 1.5, 0.4 );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$r} ), "\n";

=head2 van_laar_ln_gamma_dx

Tells you how the activity numbers of two liquids change when the share of component 1 changes, with the Van Laar equation.

Call: C<< van_laar_ln_gamma_dx($a12, $a21, $x1) >>.

Inputs: C<< a12 >> (number; none): The first parameter. It must be finite. C<< a21 >> (number; none): The second parameter. It must be finite. C<< x1 >> (number; mole fraction): The mole fraction of component 1. A finite number from 0 to 1, both included.

Result: It returns an array reference with two numbers. Two numbers: the change of C<< ln gamma >> of component 1 and of component 2 when the share of component 1 changes. They have no unit.

Errors: C<< a12 >>, C<< a21 >> or C<< x1 >> is not finite, or C<< x1 >> is outside 0 to 1 (C<< InvalidInput >>). Van Laar also needs C<< a12 >> and C<< a21 >> to be both 0, or both above 0, or both below 0. Or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(van_laar_ln_gamma_dx);
    my $r = van_laar_ln_gamma_dx( 1.0, 1.5, 0.4 );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$r} ), "\n";

=head2 van_laar_ln_gamma_dx_f32

Single precision form of L</van_laar_ln_gamma_dx>.

Call: C<< van_laar_ln_gamma_dx_f32($a12, $a21, $x1) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</van_laar_ln_gamma_dx>.

    use Math::RiceMath::Activity qw(van_laar_ln_gamma_dx_f32);
    my $r = van_laar_ln_gamma_dx_f32( 1.0, 1.5, 0.4 );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$r} ), "\n";

=head2 van_laar_gibbs_excess

Tells you the extra energy of a two-liquid mixture compared with an ideal one, with the Van Laar equation.

Call: C<< van_laar_gibbs_excess($a12, $a21, $x1) >>.

Inputs: C<< a12 >> (number; none): The first parameter. It must be finite. C<< a21 >> (number; none): The second parameter. It must be finite. C<< x1 >> (number; mole fraction): The mole fraction of component 1. A finite number from 0 to 1, both included.

Result: Returns dimensionless excess Gibbs energy C<gE/(R*t)> as a Perl number. C<R> is the gas constant.

Errors: C<< a12 >>, C<< a21 >> or C<< x1 >> is not finite, or C<< x1 >> is outside 0 to 1 (C<< InvalidInput >>). Van Laar also needs C<< a12 >> and C<< a21 >> to be both 0, or both above 0, or both below 0. Or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(van_laar_gibbs_excess);
    printf "%.6f\n", van_laar_gibbs_excess( 1.0, 1.5, 0.4 );

=head2 van_laar_gibbs_excess_f32

Single precision form of L</van_laar_gibbs_excess>.

Call: C<< van_laar_gibbs_excess_f32($a12, $a21, $x1) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</van_laar_gibbs_excess>.

    use Math::RiceMath::Activity qw(van_laar_gibbs_excess_f32);
    printf "%.6f\n", van_laar_gibbs_excess_f32( 1.0, 1.5, 0.4 );

=head2 van_laar_stability

Tells you if a two-component mixture is stable, with the Van Laar equation.

Call: C<< van_laar_stability($a12, $a21, $x1) >>.

Inputs: C<< a12 >> (number; none): The first parameter. It must be finite. C<< a21 >> (number; none): The second parameter. It must be finite. C<< x1 >> (number; mole fraction): The mole fraction of component 1. A finite number from 0 to 1, both included.

Result: It returns a number. One number C<< D >>, with no unit. C<< D = 1 + x1 * d(ln gamma 1)/d(x1) >>. A value below 0 means that the mixture is not stable (it is inside the spinodal).

Errors: C<< a12 >>, C<< a21 >> or C<< x1 >> is not finite, or C<< x1 >> is outside 0 to 1 (C<< InvalidInput >>). Van Laar also needs C<< a12 >> and C<< a21 >> to be both 0, or both above 0, or both below 0. Or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(van_laar_stability);
    printf "%.6f\n", van_laar_stability( 1.0, 1.5, 0.4 );

=head2 van_laar_stability_f32

Single precision form of L</van_laar_stability>.

Call: C<< van_laar_stability_f32($a12, $a21, $x1) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</van_laar_stability>.

    use Math::RiceMath::Activity qw(van_laar_stability_f32);
    printf "%.6f\n", van_laar_stability_f32( 1.0, 1.5, 0.4 );

=head2 bubble_pressure

Tells you the pressure at which a liquid mixture starts to boil, and what the first vapour holds.

Call: C<< bubble_pressure($psat, $x, $ln_gamma, $y) >>.

Inputs: C<< psat >> (array ref; one pressure unit (for example Pa)): The saturation pressure of each pure component at the temperature of the model. At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit. C<< ln_gamma >> (code ref; as the model): A function of yours. It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call C<< wilson_ln_gamma >> at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component in the liquid. The same length as C<< psat >>. Each must be finite and at least 0. The sum must be above 0. C<< y >> (array ref; one amount unit): The place for the vapour fractions. It must have exactly one entry for each component.

Result: It returns a number. The bubble pressure, in the unit of C<< psat >>. It also writes the vapour fractions into C<< y >>.

Errors: C<< psat >> is empty or has an entry that is not above 0, or C<< x >> has the wrong length or a bad number, or C<< y >> has the wrong length (C<< InvalidInput >>, checked in this order). Or your function C<< ln_gamma >> returns an error, and the function passes it on. Or the pressure or a fraction is not finite (C<< NoValue >>); this happens with C<< f32 >> when the pressure is too big.

    use Math::RiceMath::Activity qw(bubble_pressure margules_ln_gamma);
    my $psat = [ 8.0e4, 3.0e4 ];
    my $y    = [ 0, 0 ];
    my $ln_gamma = sub {
        my ( $x, $out ) = @_;
        @{$out} = @{ margules_ln_gamma( 1.0, 1.5, $x->[0] ) };
        return;
    };
    my $p = bubble_pressure( $psat, [ 0.3, 0.7 ], $ln_gamma, $y );
    printf "%.2f ", $p;
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$y} ), "\n";

=head2 bubble_pressure_f32

Single precision form of L</bubble_pressure>.

Call: C<< bubble_pressure_f32($psat, $x, $ln_gamma, $y) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</bubble_pressure>.

    use Math::RiceMath::Activity qw(bubble_pressure_f32 margules_ln_gamma);
    my $psat = [ 8.0e4, 3.0e4 ];
    my $y    = [ 0, 0 ];
    my $ln_gamma = sub {
        my ( $x, $out ) = @_;
        @{$out} = @{ margules_ln_gamma( 1.0, 1.5, $x->[0] ) };
        return;
    };
    my $p = bubble_pressure_f32( $psat, [ 0.3, 0.7 ], $ln_gamma, $y );
    printf "%.2f ", $p;
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$y} ), "\n";

=head2 dew_pressure

Tells you the pressure at which a vapour mixture starts to condense, and what the first drop holds.

Call: C<< dew_pressure($psat, $y, $ln_gamma, $work, $x) >>.

Inputs: C<< psat >> (array ref; one pressure unit (for example Pa)): The saturation pressure of each pure component at the temperature of the model. At least one entry. Each must be finite and above 0. Use one pressure unit, for example pascal (Pa). The result has the same unit. C<< ln_gamma >> (code ref; as the model): A function of yours. It receives the liquid composition and writes the natural logarithm of each activity coefficient. For example, it can call C<< wilson_ln_gamma >> at a fixed temperature. Negative infinity is allowed. Positive infinity and NaN are not. C<< y >> (array ref; one amount unit): The amount of each component in the vapour. The same length as C<< psat >>. Each must be finite and at least 0. The sum must be above 0. C<< work >> (array ref; count of double entries): Spare memory of the number type. It must be at least as long as C<< psat >>. C<< x >> (array ref; one amount unit (for example mol)): The place for the liquid fractions. It must have exactly one entry for each component.

Result: It returns a number. The dew pressure, in the unit of C<< psat >>. It also writes the liquid fractions into C<< x >>.

Errors: C<< psat >> is empty or has an entry that is not above 0, or C<< y >> has the wrong length or a bad number, or C<< work >> is too short, or C<< x >> has the wrong length (C<< InvalidInput >>, checked in this order). Or your function C<< ln_gamma >> returns an error. Or the pressure or a fraction is not finite (C<< NoValue >>). Or the search does not settle within 200 steps (C<< NotConverged >>).

    use Math::RiceMath::Activity qw(dew_pressure margules_ln_gamma);
    my $psat = [ 8.0e4, 3.0e4 ];
    my $x    = [ 0, 0 ];
    my $ln_gamma = sub {
        my ( $x, $out ) = @_;
        @{$out} = @{ margules_ln_gamma( 1.0, 1.5, $x->[0] ) };
        return;
    };
    my $p = dew_pressure( $psat, [ 0.3, 0.7 ], $ln_gamma, [ 0, 0 ], $x );
    printf "%.2f ", $p;
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$x} ), "\n";

=head2 dew_pressure_f32

Single precision form of L</dew_pressure>.

Call: C<< dew_pressure_f32($psat, $y, $ln_gamma, $work, $x) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</dew_pressure>.

    use Math::RiceMath::Activity qw(dew_pressure_f32 margules_ln_gamma);
    my $psat = [ 8.0e4, 3.0e4 ];
    my $x    = [ 0, 0 ];
    my $ln_gamma = sub {
        my ( $x, $out ) = @_;
        @{$out} = @{ margules_ln_gamma( 1.0, 1.5, $x->[0] ) };
        return;
    };
    my $p = dew_pressure_f32( $psat, [ 0.3, 0.7 ], $ln_gamma, [ 0, 0 ], $x );
    printf "%.2f ", $p;
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$x} ), "\n";

=head2 dhll_ln_gamma

Returns one number for a salt in water: the Debye-Hueckel limiting law. Inputs and limits are in F<docs/perl.md>. Invalid input throws C<InvalidInput> with the argument name in C<field>.

Call: C<< dhll_ln_gamma($a, $z_plus, $z_minus, $ionic_strength) >>.

    use Math::RiceMath::Activity qw(dhll_ln_gamma);
    printf "%.6f\n", dhll_ln_gamma(1.1743, 1, 1, 0.01);

This prints C<-0.117430>.

=head2 dhll_ln_gamma_f32

Single precision form of L</dhll_ln_gamma>. Same arguments and errors.

Call: C<< dhll_ln_gamma_f32($a, $z_plus, $z_minus, $ionic_strength) >>.

    use Math::RiceMath::Activity qw(dhll_ln_gamma_f32);
    printf "%.6f\n", dhll_ln_gamma_f32(1.1743, 1, 1, 0.01);

=head2 edh_ln_gamma

Returns one number for a salt in water: the extended Debye-Hueckel equation. Inputs and limits are in F<docs/perl.md>. Invalid input throws C<InvalidInput> with the argument name in C<field>.

Call: C<< edh_ln_gamma($a, $ba, $z_plus, $z_minus, $ionic_strength) >>.

    use Math::RiceMath::Activity qw(edh_ln_gamma);
    printf "%.6f\n", edh_ln_gamma(1.1743, 1.5, 1, 1, 0.01);

This prints C<-0.102113>.

=head2 edh_ln_gamma_f32

Single precision form of L</edh_ln_gamma>. Same arguments and errors.

Call: C<< edh_ln_gamma_f32($a, $ba, $z_plus, $z_minus, $ionic_strength) >>.

    use Math::RiceMath::Activity qw(edh_ln_gamma_f32);
    printf "%.6f\n", edh_ln_gamma_f32(1.1743, 1.5, 1, 1, 0.01);

=head2 davies_ln_gamma

Returns one number for a salt in water: the Davies equation. Inputs and limits are in F<docs/perl.md>. Invalid input throws C<InvalidInput> with the argument name in C<field>.

Call: C<< davies_ln_gamma($a, $z_plus, $z_minus, $ionic_strength) >>.

    use Math::RiceMath::Activity qw(davies_ln_gamma);
    printf "%.6f\n", davies_ln_gamma(1.1743, 1, 1, 0.01);

This prints C<-0.103232>.

=head2 davies_ln_gamma_f32

Single precision form of L</davies_ln_gamma>. Same arguments and errors.

Call: C<< davies_ln_gamma_f32($a, $z_plus, $z_minus, $ionic_strength) >>.

    use Math::RiceMath::Activity qw(davies_ln_gamma_f32);
    printf "%.6f\n", davies_ln_gamma_f32(1.1743, 1, 1, 0.01);

=head2 pitzer_ln_gamma

Returns one number for a salt in water: the Pitzer equation for one salt. Inputs and limits are in F<docs/perl.md>. Invalid input throws C<InvalidInput> with the argument name in C<field>.

Call: C<< pitzer_ln_gamma($a_phi, $beta0, $beta1, $c_phi, $alpha, $z_m, $z_x, $nu_m, $nu_x, $molality) >>.

    use Math::RiceMath::Activity qw(pitzer_ln_gamma);
    printf "%.6f\n", pitzer_ln_gamma(0.39, 0.1, 0.2, 0, 2, 1, 1, 1, 1, 1);

This prints C<-0.403304>.

=head2 pitzer_ln_gamma_f32

Single precision form of L</pitzer_ln_gamma>. Same arguments and errors.

Call: C<< pitzer_ln_gamma_f32($a_phi, $beta0, $beta1, $c_phi, $alpha, $z_m, $z_x, $nu_m, $nu_x, $molality) >>.

    use Math::RiceMath::Activity qw(pitzer_ln_gamma_f32);
    printf "%.6f\n", pitzer_ln_gamma_f32(0.39, 0.1, 0.2, 0, 2, 1, 1, 1, 1, 1);

=head2 pitzer_osmotic_coefficient

Returns one number for a salt in water: the Pitzer osmotic coefficient of one salt. Inputs and limits are in F<docs/perl.md>. Invalid input throws C<InvalidInput> with the argument name in C<field>.

Call: C<< pitzer_osmotic_coefficient($a_phi, $beta0, $beta1, $c_phi, $alpha, $z_m, $z_x, $nu_m, $nu_x, $molality) >>.

    use Math::RiceMath::Activity qw(pitzer_osmotic_coefficient);
    printf "%.6f\n", pitzer_osmotic_coefficient(0.39, 0.1, 0.2, 0, 2, 1, 1, 1, 1, 1);

This prints C<0.949794>.

=head2 pitzer_osmotic_coefficient_f32

Single precision form of L</pitzer_osmotic_coefficient>. Same arguments and errors.

Call: C<< pitzer_osmotic_coefficient_f32($a_phi, $beta0, $beta1, $c_phi, $alpha, $z_m, $z_x, $nu_m, $nu_x, $molality) >>.

    use Math::RiceMath::Activity qw(pitzer_osmotic_coefficient_f32);
    printf "%.6f\n", pitzer_osmotic_coefficient_f32(0.39, 0.1, 0.2, 0, 2, 1, 1, 1, 1, 1);

=head2 wilson_ln_gamma_dt

Tells you how the activity numbers change with temperature with the Wilson model.

Call: C<< wilson_ln_gamma_dt($lambda, $t, $x, $work, $out) >>.

Inputs: C<< lambda >> (hash ref; none): The interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets C<< n >>. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. C<< work >> (array ref; count of double entries): Spare memory of double numbers. Give at least C<< 4 * n >> entries. C<< out >> (array ref; none): The place for the answers, with the length named under Result.

Result: It returns the C<< out >> array reference with C<< n >> numbers, one for each component: the change of C<< ln gamma >> per kelvin, in 1/K.

Errors: An input check fails (C<< InvalidInput >> names the input), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(wilson_ln_gamma_dt);
    my $lambda = { n => 2, a => [ 0, 0.4, -0.2, 0 ] };
    my $x = [ 0.3, 0.7 ];
    my $work = [ (0) x 8 ];
    my $out = [ (0) x 2 ];
    my $val = wilson_ln_gamma_dt( $lambda, 330, $x, $work, $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$val} ), "\n";

This prints: C<< -0.000000 -0.000000 >>.

=head2 wilson_ln_gamma_dt_f32

Single precision form of L</wilson_ln_gamma_dt>.

Call: C<< wilson_ln_gamma_dt_f32($lambda, $t, $x, $work, $out) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</wilson_ln_gamma_dt>.

    use Math::RiceMath::Activity qw(wilson_ln_gamma_dt_f32);
    my $lambda = { n => 2, a => [ 0, 0.4, -0.2, 0 ] };
    my $x = [ 0.3, 0.7 ];
    my $work = [ (0) x 8 ];
    my $out = [ (0) x 2 ];
    my $val = wilson_ln_gamma_dt_f32( $lambda, 330, $x, $work, $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$val} ), "\n";

=head2 wilson_excess_enthalpy

Calculates the excess enthalpy with the Wilson model.

Call: C<< wilson_excess_enthalpy($lambda, $t, $x, $work) >>.

Inputs: C<< lambda >> (hash ref; none): The interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets C<< n >>. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. C<< work >> (array ref; count of double entries): Spare memory of double numbers. Give at least C<< 4 * n >> entries.

Result: It returns one number: the excess enthalpy of the mixture, for one mole of mixture. It uses the unit J/mol.

Errors: An input check fails (C<< InvalidInput >> names the input), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(wilson_excess_enthalpy);
    my $lambda = { n => 2, a => [ 0, 0.4, -0.2, 0 ] };
    my $x = [ 0.3, 0.7 ];
    my $work = [ (0) x 8 ];
    my $result = wilson_excess_enthalpy( $lambda, 330, $x, $work );
    print sprintf( q{%.6f}, $result ), "\n";

This prints: C<< -0.000000 >>.

=head2 wilson_excess_enthalpy_f32

Single precision form of L</wilson_excess_enthalpy>.

Call: C<< wilson_excess_enthalpy_f32($lambda, $t, $x, $work) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</wilson_excess_enthalpy>.

    use Math::RiceMath::Activity qw(wilson_excess_enthalpy_f32);
    my $lambda = { n => 2, a => [ 0, 0.4, -0.2, 0 ] };
    my $x = [ 0.3, 0.7 ];
    my $work = [ (0) x 8 ];
    my $result = wilson_excess_enthalpy_f32( $lambda, 330, $x, $work );
    print sprintf( q{%.6f}, $result ), "\n";

=head2 wilson_ln_gamma_dn

Tells you how the activity numbers change when you add more of one component with the Wilson model.

Call: C<< wilson_ln_gamma_dn($lambda, $t, $x, $work, $out) >>.

Inputs: C<< lambda >> (hash ref; none): The interaction table. For Wilson, each entry is the natural logarithm of the Wilson number. Its size sets C<< n >>. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. C<< work >> (array ref; count of double entries): Spare memory of double numbers. Give at least C<< 4 * n >> entries. C<< out >> (array ref; none): The place for the answers, with the length named under Result.

Result: It returns the C<< out >> array reference with C<< n * n >> numbers, row by row. Entry C<< i * n + k >> is the total amount times the change of C<< ln gamma >> of component C<< i >> when you add component C<< k >>. They have no unit.

Errors: An input check fails (C<< InvalidInput >> names the input), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(wilson_ln_gamma_dn);
    my $lambda = { n => 2, a => [ 0, 0.4, -0.2, 0 ] };
    my $x = [ 0.3, 0.7 ];
    my $work = [ (0) x 8 ];
    my $out = [ (0) x 4 ];
    my $val = wilson_ln_gamma_dn( $lambda, 330, $x, $work, $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$val} ), "\n";

This prints: C<< 0.202969 -0.086987 -0.086987 0.037280 >>.

=head2 wilson_ln_gamma_dn_f32

Single precision form of L</wilson_ln_gamma_dn>.

Call: C<< wilson_ln_gamma_dn_f32($lambda, $t, $x, $work, $out) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</wilson_ln_gamma_dn>.

    use Math::RiceMath::Activity qw(wilson_ln_gamma_dn_f32);
    my $lambda = { n => 2, a => [ 0, 0.4, -0.2, 0 ] };
    my $x = [ 0.3, 0.7 ];
    my $work = [ (0) x 8 ];
    my $out = [ (0) x 4 ];
    my $val = wilson_ln_gamma_dn_f32( $lambda, 330, $x, $work, $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$val} ), "\n";

=head2 nrtl_ln_gamma_dt

Tells you how the activity numbers change with temperature with the NRTL model.

Call: C<< nrtl_ln_gamma_dt($tau, $alpha, $t, $x, $alpha_dt, $work, $out) >>.

Inputs: C<< tau >> (hash ref; none): The interaction table. Its size sets C<< n >>. C<< alpha >> (array ref; none): The non-randomness numbers, C<< n * n >> entries, row by row. Each must be finite and at least 0. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. C<< alpha_dt >> (array ref; 1/K): The change of each C<< alpha >> with temperature, C<< n * n >> entries. C<< work >> (array ref; count of double entries): Spare memory of double numbers. Give at least C<< 4 * n >> entries. C<< out >> (array ref; none): The place for the answers, with the length named under Result.

Result: It returns the C<< out >> array reference with C<< n >> numbers, one for each component: the change of C<< ln gamma >> per kelvin, in 1/K.

Errors: An input check fails (C<< InvalidInput >> names the input), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(nrtl_ln_gamma_dt);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $alpha = [ 0, 0.3, 0.3, 0 ];
    my $alpha_dt = [ map { $_ / 1024 } @{$alpha} ];
    my $x = [ 0.3, 0.7 ];
    my $work = [ (0) x 8 ];
    my $out = [ (0) x 2 ];
    my $val = nrtl_ln_gamma_dt( $tau, $alpha, 330, $x, $alpha_dt, $work, $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$val} ), "\n";

This prints: C<< 0.003249 0.000453 >>.

=head2 nrtl_ln_gamma_dt_f32

Single precision form of L</nrtl_ln_gamma_dt>.

Call: C<< nrtl_ln_gamma_dt_f32($tau, $alpha, $t, $x, $alpha_dt, $work, $out) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</nrtl_ln_gamma_dt>.

    use Math::RiceMath::Activity qw(nrtl_ln_gamma_dt_f32);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $alpha = [ 0, 0.3, 0.3, 0 ];
    my $alpha_dt = [ map { $_ / 1024 } @{$alpha} ];
    my $x = [ 0.3, 0.7 ];
    my $work = [ (0) x 8 ];
    my $out = [ (0) x 2 ];
    my $val = nrtl_ln_gamma_dt_f32( $tau, $alpha, 330, $x, $alpha_dt, $work, $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$val} ), "\n";

=head2 nrtl_excess_enthalpy

Calculates the excess enthalpy with the NRTL model.

Call: C<< nrtl_excess_enthalpy($tau, $alpha, $t, $x, $alpha_dt, $work) >>.

Inputs: C<< tau >> (hash ref; none): The interaction table. Its size sets C<< n >>. C<< alpha >> (array ref; none): The non-randomness numbers, C<< n * n >> entries, row by row. Each must be finite and at least 0. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. C<< alpha_dt >> (array ref; 1/K): The change of each C<< alpha >> with temperature, C<< n * n >> entries. C<< work >> (array ref; count of double entries): Spare memory of double numbers. Give at least C<< 4 * n >> entries.

Result: It returns one number: the excess enthalpy of the mixture, for one mole of mixture. It uses the unit J/mol.

Errors: An input check fails (C<< InvalidInput >> names the input), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(nrtl_excess_enthalpy);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $alpha = [ 0, 0.3, 0.3, 0 ];
    my $alpha_dt = [ map { $_ / 1024 } @{$alpha} ];
    my $x = [ 0.3, 0.7 ];
    my $work = [ (0) x 8 ];
    my $result = nrtl_excess_enthalpy( $tau, $alpha, 330, $x, $alpha_dt, $work );
    print sprintf( q{%.6f}, $result ), "\n";

This prints: C<< -1169.804224 >>.

=head2 nrtl_excess_enthalpy_f32

Single precision form of L</nrtl_excess_enthalpy>.

Call: C<< nrtl_excess_enthalpy_f32($tau, $alpha, $t, $x, $alpha_dt, $work) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</nrtl_excess_enthalpy>.

    use Math::RiceMath::Activity qw(nrtl_excess_enthalpy_f32);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $alpha = [ 0, 0.3, 0.3, 0 ];
    my $alpha_dt = [ map { $_ / 1024 } @{$alpha} ];
    my $x = [ 0.3, 0.7 ];
    my $work = [ (0) x 8 ];
    my $result = nrtl_excess_enthalpy_f32( $tau, $alpha, 330, $x, $alpha_dt, $work );
    print sprintf( q{%.6f}, $result ), "\n";

=head2 uniquac_ln_gamma_dt

Tells you how the activity numbers change with temperature with the UNIQUAC model.

Call: C<< uniquac_ln_gamma_dt($r, $q, $tau, $t, $x, $work, $out) >>.

Inputs: C<< r >> (array ref; none): The size number of each component. Each must be finite and above 0. C<< q >> (array ref; none): The surface number of each component. The same length as C<< r >>. Each must be finite and above 0. C<< tau >> (hash ref; none): The interaction table. Its size sets C<< n >>. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. C<< work >> (array ref; count of double entries): Spare memory of double numbers. Give at least C<< 4 * n >> entries. C<< out >> (array ref; none): The place for the answers, with the length named under Result.

Result: It returns the C<< out >> array reference with C<< n >> numbers, one for each component: the change of C<< ln gamma >> per kelvin, in 1/K.

Errors: An input check fails (C<< InvalidInput >> names the input), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(uniquac_ln_gamma_dt);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $r = [ 1.2, 0.9 ];
    my $q = [ 1.1, 0.8 ];
    my $x = [ 0.3, 0.7 ];
    my $work = [ (0) x 8 ];
    my $out = [ (0) x 2 ];
    my $val = uniquac_ln_gamma_dt( $r, $q, $tau, 330, $x, $work, $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$val} ), "\n";

This prints: C<< -0.001009 -0.000474 >>.

=head2 uniquac_ln_gamma_dt_f32

Single precision form of L</uniquac_ln_gamma_dt>.

Call: C<< uniquac_ln_gamma_dt_f32($r, $q, $tau, $t, $x, $work, $out) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</uniquac_ln_gamma_dt>.

    use Math::RiceMath::Activity qw(uniquac_ln_gamma_dt_f32);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $r = [ 1.2, 0.9 ];
    my $q = [ 1.1, 0.8 ];
    my $x = [ 0.3, 0.7 ];
    my $work = [ (0) x 8 ];
    my $out = [ (0) x 2 ];
    my $val = uniquac_ln_gamma_dt_f32( $r, $q, $tau, 330, $x, $work, $out );
    print join( q{ }, map { sprintf q{%.6f}, $_ } @{$val} ), "\n";

=head2 uniquac_excess_enthalpy

Calculates the excess enthalpy with the UNIQUAC model.

Call: C<< uniquac_excess_enthalpy($r, $q, $tau, $t, $x, $work) >>.

Inputs: C<< r >> (array ref; none): The size number of each component. Each must be finite and above 0. C<< q >> (array ref; none): The surface number of each component. The same length as C<< r >>. Each must be finite and above 0. C<< tau >> (hash ref; none): The interaction table. Its size sets C<< n >>. C<< t >> (number; K): The temperature in kelvin (K). It must be finite and above 0. Do not use degrees Celsius. C<< x >> (array ref; one amount unit (for example mol)): The amount of each component. Each amount must be finite and at least 0. The sum must be above 0. The function turns the amounts into fractions. C<< work >> (array ref; count of double entries): Spare memory of double numbers. Give at least C<< 4 * n >> entries.

Result: It returns one number: the excess enthalpy of the mixture, for one mole of mixture. It uses the unit J/mol.

Errors: An input check fails (C<< InvalidInput >> names the input), or C<< NoValue >> when the result is not finite or does not fit in the output type.

    use Math::RiceMath::Activity qw(uniquac_excess_enthalpy);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $r = [ 1.2, 0.9 ];
    my $q = [ 1.1, 0.8 ];
    my $x = [ 0.3, 0.7 ];
    my $work = [ (0) x 8 ];
    my $result = uniquac_excess_enthalpy( $r, $q, $tau, 330, $x, $work );
    print sprintf( q{%.6f}, $result ), "\n";

This prints: C<< 574.790956 >>.

=head2 uniquac_excess_enthalpy_f32

Single precision form of L</uniquac_excess_enthalpy>.

Call: C<< uniquac_excess_enthalpy_f32($r, $q, $tau, $t, $x, $work) >>. See L</NUMBER TYPES AND ACCURACY> for precision. Domains, return structure and errors follow L</uniquac_excess_enthalpy>.

    use Math::RiceMath::Activity qw(uniquac_excess_enthalpy_f32);
    my $tau = { n => 2, a => [ 0, -0.3, 0.2, 0 ], b => [ 0, -150, -420, 0 ] };
    my $r = [ 1.2, 0.9 ];
    my $q = [ 1.1, 0.8 ];
    my $x = [ 0.3, 0.7 ];
    my $work = [ (0) x 8 ];
    my $result = uniquac_excess_enthalpy_f32( $r, $q, $tau, 330, $x, $work );
    print sprintf( q{%.6f}, $result ), "\n";

=head2 unifac_dt_work_len

Returns the required number of double scratch entries for temperature derivatives and excess enthalpy in either UNIFAC model.
Call: C<< unifac_dt_work_len($g) >>, where C<g> is the number of subgroups (the length of C<< $groups->{r} >>).
The result is a nonnegative integer; overflow saturates at the native C<size_t> maximum.

    use Math::RiceMath::Activity qw(unifac_dt_work_len);
    my $length = unifac_dt_work_len(3);

=head2 unifac_dn_work_len

Returns the required number of double scratch entries for composition derivatives in either UNIFAC model.
Call: C<< unifac_dn_work_len($g) >>, where C<g> is the number of subgroups (the length of C<< $groups->{r} >>).
The result is a nonnegative integer; overflow saturates at the native C<size_t> maximum.

    use Math::RiceMath::Activity qw(unifac_dn_work_len);
    my $length = unifac_dn_work_len(3);

=head2 unifac_ln_gamma_dt

Calculates original UNIFAC temperature derivatives.
Call: C<< unifac_ln_gamma_dt($groups, $psi, $t, $x, $work, $out) >>.

The C<groups> and C<psi> hashes follow L</unifac_ln_gamma>. Temperature C<t> must be finite and positive (K).
C<x> contains finite, nonnegative component amounts with a positive finite sum; zero amounts are allowed.
Supply at least C<< unifac_dt_work_len(g) >> double entries in C<work>.
Returns C<out> with one temperature derivative of the activity logarithm per component, in inverse kelvin.
Errors use the same exception classes as L</unifac_ln_gamma>, including C<InvalidInput> for wrong scratch or output lengths and C<NoValue> for non-finite results.

    use Math::RiceMath::Activity qw(unifac_ln_gamma_dt unifac_dt_work_len);
    my $groups = { n => 2, m => 2, r => [ 1, 1 ], q => [ 1, 1 ],
        main => [ 0, 1 ], nu => [ 1, 0, 0, 1 ] };
    my $psi = { n => 2, b => [ 0, -100, -200, 0 ] };
    my $work = [ (0) x unifac_dt_work_len(2) ];
    my $out = [ (0) x 2 ];
    unifac_ln_gamma_dt( $groups, $psi, 320, [ 1, 2 ], $work, $out );

=head2 unifac_excess_enthalpy

Calculates original UNIFAC excess enthalpy.
Call: C<< unifac_excess_enthalpy($groups, $psi, $t, $x, $work) >>.

The C<groups> and C<psi> hashes follow L</unifac_ln_gamma>. Temperature C<t> must be finite and positive (K).
C<x> contains finite, nonnegative component amounts with a positive finite sum; zero amounts are allowed.
Supply at least C<< unifac_dt_work_len(g) >> double entries in C<work>.
Returns excess molar enthalpy as a number in J/mol.
Errors use the same exception classes as L</unifac_ln_gamma>, including C<InvalidInput> for wrong scratch or output lengths and C<NoValue> for non-finite results.

    use Math::RiceMath::Activity qw(unifac_excess_enthalpy unifac_dt_work_len);
    my $groups = { n => 2, m => 2, r => [ 1, 1 ], q => [ 1, 1 ],
        main => [ 0, 1 ], nu => [ 1, 0, 0, 1 ] };
    my $psi = { n => 2, b => [ 0, -100, -200, 0 ] };
    my $work = [ (0) x unifac_dt_work_len(2) ];
    my $enthalpy = unifac_excess_enthalpy( $groups, $psi, 320, [ 1, 2 ], $work );

=head2 unifac_ln_gamma_dn

Calculates original UNIFAC composition derivatives.
Call: C<< unifac_ln_gamma_dn($groups, $psi, $t, $x, $work, $out) >>.

The C<groups> and C<psi> hashes follow L</unifac_ln_gamma>. Temperature C<t> must be finite and positive (K).
C<x> contains finite, nonnegative component amounts with a positive finite sum; zero amounts are allowed.
Supply at least C<< unifac_dn_work_len(g) >> double entries in C<work>.
Returns C<out> with C<n * n> entries in row-major order: C<sum(x) * d(ln gamma_i)/d(x_j)>. These derivatives are dimensionless.
Errors use the same exception classes as L</unifac_ln_gamma>, including C<InvalidInput> for wrong scratch or output lengths and C<NoValue> for non-finite results.

    use Math::RiceMath::Activity qw(unifac_ln_gamma_dn unifac_dn_work_len);
    my $groups = { n => 2, m => 2, r => [ 1, 1 ], q => [ 1, 1 ],
        main => [ 0, 1 ], nu => [ 1, 0, 0, 1 ] };
    my $psi = { n => 2, b => [ 0, -100, -200, 0 ] };
    my $work = [ (0) x unifac_dn_work_len(2) ];
    my $out = [ (0) x 4 ];
    unifac_ln_gamma_dn( $groups, $psi, 320, [ 1, 2 ], $work, $out );

=head2 unifac_dortmund_ln_gamma_dt

Calculates Dortmund UNIFAC temperature derivatives.
Call: C<< unifac_dortmund_ln_gamma_dt($groups, $psi, $t, $x, $work, $out) >>.

The C<groups> and C<psi> hashes follow L</unifac_ln_gamma>. Temperature C<t> must be finite and positive (K).
C<x> contains finite, nonnegative component amounts with a positive finite sum; zero amounts are allowed.
Supply at least C<< unifac_dt_work_len(g) >> double entries in C<work>.
Returns C<out> with one temperature derivative of the activity logarithm per component, in inverse kelvin.
Errors use the same exception classes as L</unifac_ln_gamma>, including C<InvalidInput> for wrong scratch or output lengths and C<NoValue> for non-finite results.

    use Math::RiceMath::Activity qw(unifac_dortmund_ln_gamma_dt unifac_dt_work_len);
    my $groups = { n => 2, m => 2, r => [ 1, 1 ], q => [ 1, 1 ],
        main => [ 0, 1 ], nu => [ 1, 0, 0, 1 ] };
    my $psi = { n => 2, b => [ 0, -100, -200, 0 ] };
    my $work = [ (0) x unifac_dt_work_len(2) ];
    my $out = [ (0) x 2 ];
    unifac_dortmund_ln_gamma_dt( $groups, $psi, 320, [ 1, 2 ], $work, $out );

=head2 unifac_dortmund_excess_enthalpy

Calculates Dortmund UNIFAC excess enthalpy.
Call: C<< unifac_dortmund_excess_enthalpy($groups, $psi, $t, $x, $work) >>.

The C<groups> and C<psi> hashes follow L</unifac_ln_gamma>. Temperature C<t> must be finite and positive (K).
C<x> contains finite, nonnegative component amounts with a positive finite sum; zero amounts are allowed.
Supply at least C<< unifac_dt_work_len(g) >> double entries in C<work>.
Returns excess molar enthalpy as a number in J/mol.
Errors use the same exception classes as L</unifac_ln_gamma>, including C<InvalidInput> for wrong scratch or output lengths and C<NoValue> for non-finite results.

    use Math::RiceMath::Activity qw(unifac_dortmund_excess_enthalpy unifac_dt_work_len);
    my $groups = { n => 2, m => 2, r => [ 1, 1 ], q => [ 1, 1 ],
        main => [ 0, 1 ], nu => [ 1, 0, 0, 1 ] };
    my $psi = { n => 2, b => [ 0, -100, -200, 0 ] };
    my $work = [ (0) x unifac_dt_work_len(2) ];
    my $enthalpy = unifac_dortmund_excess_enthalpy( $groups, $psi, 320, [ 1, 2 ], $work );

=head2 unifac_dortmund_ln_gamma_dn

Calculates Dortmund UNIFAC composition derivatives.
Call: C<< unifac_dortmund_ln_gamma_dn($groups, $psi, $t, $x, $work, $out) >>.

The C<groups> and C<psi> hashes follow L</unifac_ln_gamma>. Temperature C<t> must be finite and positive (K).
C<x> contains finite, nonnegative component amounts with a positive finite sum; zero amounts are allowed.
Supply at least C<< unifac_dn_work_len(g) >> double entries in C<work>.
Returns C<out> with C<n * n> entries in row-major order: C<sum(x) * d(ln gamma_i)/d(x_j)>. These derivatives are dimensionless.
Errors use the same exception classes as L</unifac_ln_gamma>, including C<InvalidInput> for wrong scratch or output lengths and C<NoValue> for non-finite results.

    use Math::RiceMath::Activity qw(unifac_dortmund_ln_gamma_dn unifac_dn_work_len);
    my $groups = { n => 2, m => 2, r => [ 1, 1 ], q => [ 1, 1 ],
        main => [ 0, 1 ], nu => [ 1, 0, 0, 1 ] };
    my $psi = { n => 2, b => [ 0, -100, -200, 0 ] };
    my $work = [ (0) x unifac_dn_work_len(2) ];
    my $out = [ (0) x 4 ];
    unifac_dortmund_ln_gamma_dn( $groups, $psi, 320, [ 1, 2 ], $work, $out );

=head1 ERRORS

A failed C call throws an object from L<Math::RiceMath::Activity::Error>. Catch it with C<eval>. Save C<$@> immediately. Use C<< $error->isa('Math::RiceMath::Activity::Error') >> to identify it. The following classes inherit from that base class:

C<Math::RiceMath::Activity::Error::InvalidInput>: An input fails a domain or length check. C<field> names it. C<reason> explains the rule.

C<Math::RiceMath::Activity::Error::NoValue>: An intermediate value or result is not finite. A result can also exceed the output type's range.

C<Math::RiceMath::Activity::Error::NotConverged>: The dew pressure iteration did not converge within 200 steps. C<found> holds the step count.

C<Math::RiceMath::Activity::Error::NullPointer>: A required C pointer is null. C<position> identifies the C parameter. Normal Perl array calls supply their own buffers.

C<Math::RiceMath::Activity::Error::Panic>: The C library caught a Rust panic with the C<std> feature.

C<Math::RiceMath::Activity::Error::UnknownError>: The C library returned an unrecognized core error variant or status kind.

C<Math::RiceMath::Activity::Error::LibraryNotFound>: The native library cannot be found. The message names C<RICEMATH_ACTIVITY_LIB>, the platform library file and the prebuilt release URL. A missing explicit override fails without a fallback.

All classes have the same accessors. C<status> is the complete C status. C<kind> is its error kind number. C<kind_name> is its name, such as C<invalid_input>. C<field> and C<reason> retain the core detail text. C<position> is the zero-based C parameter position, including lengths and outputs. It is C<undef> when no parameter applies. C<expected> and C<found> give counts or sizes. C<index> identifies a bad array entry. C<expected_value> and C<found_value> give numeric values. These five fields are C<undef> unless the C detail mask sets them. Each call owns its detail record. No error state is kept between calls. Library discovery errors have a message but no C detail fields. Missing fields return C<undef>. The object stringifies to its message. There is no separate C<message> accessor. The inherited C<throw> method accepts named fields and throws an object. Callback exceptions are rethrown unchanged after C returns. They need not belong to these classes.

=head1 NUMBER TYPES AND ACCURACY

Use Perl numbers for numeric inputs. Floating arguments and array entries are packed as native doubles. Numeric strings follow Perl's numeric conversion rules. This interface does not provide arbitrary precision or preserve decimal strings exactly. Counts C<n>, C<m>, C<g> and main-group indices use native unsigned size integers. Supply whole values in the platform's range. Subgroup counts C<nu> use floating entries but must be whole numbers.

The C<_f32> forms round floating inputs and outputs to native float. The Rust core calculates in double precision for both types. Model scratch stays double. Dew scratch uses the result precision. C<unifac_work_len_f32> is an integer alias of C<unifac_work_len>. A floating result outside the output range throws C<NoValue>.

The Rust code was compared with a 60-digit mpmath reference for both float types. The Perl guide reports largest fixture errors of 168 times C<eps * scale> for C<f64> and 182 for C<f32>. These are rounded measurements from test cases. They are not bounds for all inputs. C<eps> is machine epsilon. For logarithms and excess energy, C<scale> is the larger of the absolute reference value and 1. For pressures and phase fractions, it is the absolute reference value. Zero must be exact. The Perl bindings call the same Rust core through C and preserve its result bits.

=head1 SEE ALSO

L<Math::RiceMath::Activity::Error>, L<Math::RiceMath::Activity::FFI>, L<Math::RiceMath>, L<FFI::Platypus>, L<https://github.com/ricemath/ricemath-activity/blob/HEAD/docs/perl.md>, L<https://ricemath.com/>.

=head1 SUPPORT

Report faults and ask questions at L<https://github.com/ricemath/ricemath-activity/issues>. Read the module documentation at L<https://metacpan.org/pod/Math::RiceMath::Activity>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option. See the distribution's LICENSE file. The author's home page is L<https://justanyone.com>.

=cut
