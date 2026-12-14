package main;

use strict;
use warnings;
use Test2::V0;
use version                  ();
use Math::RiceMath::Activity qw(margules_ln_gamma margules_gibbs_excess margules_stability);
use Math::RiceMath::Activity::FFI;

# Given each platform name, when the file names are listed, then they match the platform.
is( [ Math::RiceMath::Activity::FFI::library_names('MSWin32') ],
    [qw(ricemath_activity_capi.dll libricemath_activity_capi.dll)],
    'MSWin32 names'
);
is( [ Math::RiceMath::Activity::FFI::library_names('darwin') ],
    ['libricemath_activity_capi.dylib'],
    'darwin name'
);
is( [ Math::RiceMath::Activity::FFI::library_names('linux') ],
    ['libricemath_activity_capi.so'],
    'linux name'
);

# Given RICEMATH_ACTIVITY_LIB names a missing file, when the library is sought, then LibraryNotFound names it.
{
    local $ENV{RICEMATH_ACTIVITY_LIB} = '/nonexistent/ricemath/missing-library';
    my $error = dies { Math::RiceMath::Activity::FFI::find_library() };
    isa_ok( $error, ['Math::RiceMath::Activity::Error::LibraryNotFound'], 'error class' );
    like( "$error", qr{RICEMATH_ACTIVITY_LIB}xms, 'message names the variable' );
    like(
        "$error",
        qr{https://github[.]com/ricemath/ricemath-activity/releases}xms,
        'message names the releases URL'
    );
}

# Given the strict version, when it is checked, then it is accepted.
ok( version::is_strict($Math::RiceMath::Activity::VERSION), 'VERSION is strict' );

# Given a native library, when core functions run, then they return numbers.
my $found = eval { Math::RiceMath::Activity::FFI::find_library() };
SKIP: {
    skip 'no native ricemath library is installed', 3 if !defined $found;
    my $gamma = margules_ln_gamma( 1.0, 1.5, 0.4 );
    is( scalar @{$gamma}, 2, 'margules_ln_gamma returns two values' );
    ok( margules_gibbs_excess( 1.0, 1.5, 0.4 ) > 0,  'margules_gibbs_excess is positive' );
    ok( defined margules_stability( 1.0, 1.5, 0.4 ), 'margules_stability returns a value' );
}
diag('no native ricemath library found; live FFI calls skipped') if !defined $found;

done_testing;

1;
