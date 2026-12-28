<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Activity\Activity;
use RiceMath\Activity\ActivityException;
use RiceMath\Activity\ErrorKind;
use RiceMath\Activity\Groups;
use RiceMath\Activity\Interaction;
use RiceMath\Activity\Measured;
use RiceMath\Activity\Unifac;

function fails(callable $call): ?ActivityException
{
    try {
        $call();
    } catch (ActivityException $error) {
        return $error;
    }
    return null;
}

$e = fails(fn() => Activity::margulesGibbsExcess(1.0, 1.0, -0.1));
T::check($e !== null && $e->kind === ErrorKind::InvalidInput, 'x1 below 0');
T::check($e !== null && $e->field === 'x1' && $e->position === 2 && $e->reason !== '', 'field, position, reason');
$e = fails(fn() => Activity::margulesLnGammaF32(NAN, 1.0, 0.5));
T::check($e !== null && $e->kind === ErrorKind::InvalidInput && $e->field === 'a12', 'NaN input, float form');

// A table of the wrong size: the sizes are in the detail.
$table = new Interaction(2, [0.0, 0.1, 0.2], [], [], []);
$e = fails(fn() => Activity::wilsonLnGamma($table, 300.0, [0.5, 0.5]));
T::check($e !== null && $e->kind === ErrorKind::InvalidInput, 'a table of the wrong size');
T::check($e !== null && $e->field === 'a' && str_contains($e->reason, 'length'), 'field and reason of the size error');
$e = fails(fn() => Activity::wilsonLnGamma(new Interaction(2), -1.0, [0.5, 0.5]));
T::check($e !== null && $e->field === 't', 'a negative temperature');

// A bad standard deviation.
$e = fails(fn() => Activity::margulesLnGammaU(new Measured(1.0, -1.0), new Measured(1.0), new Measured(0.5)));
T::check($e !== null && $e->kind === ErrorKind::BadStdDev, 'a negative standard deviation');
$e = fails(fn() => Activity::margulesGibbsExcessPropagate([1.0, 1.0, 0.5], [0.1, 0.1, 0.1], [[1.0, 2.0, 0.0], [2.0, 1.0, 0.0], [0.0, 0.0, 1.0]]));
T::check($e !== null && $e->kind === ErrorKind::BadCorrelation, 'a bad correlation matrix');

// A callback that fails: its exception passes through; a callback that gives NaN is an error.
$thrown = null;
try {
    Activity::bubblePressure([1.0, 2.0], [0.5, 0.5], function (array $x): array {
        throw new LogicException('stop');
    });
} catch (LogicException $error) {
    $thrown = $error;
}
T::check($thrown !== null && $thrown->getMessage() === 'stop', 'the exception of a callback is rethrown');
$e = fails(fn() => Activity::bubblePressure([1.0, 2.0], [0.5, 0.5], fn(array $x): array => [NAN, NAN]));
T::check($e !== null, 'a callback with NaN is an error');
$wrong = null;
try {
    Activity::dewPressure([1.0, 2.0], [0.5, 0.5], fn(array $x): array => [0.0]);
} catch (UnexpectedValueException $error) {
    $wrong = $error;
}
T::check($wrong !== null, 'a callback with a wrong count is an error');

// Texts and kinds.
T::check(Activity::errorKind(257) === 1, 'error_kind');
T::check(Activity::errorKindName(1) === 'invalid_input', 'error_kind_name');
T::check(Activity::version() !== '', 'version');
T::check(ErrorKind::fromCode(2 + 256) === ErrorKind::NoValue, 'enum from code');
T::check(ErrorKind::fromCode(200) === ErrorKind::UnknownError, 'enum from an unknown code');
T::check(Activity::noteText(1) !== '' && Activity::noteText(0) === 'nothing to report', 'note_text');

// UNIFAC with a bad group table.
$groups = new Groups(1, 1, [1.0], [1.0], [0], []);
$e = fails(fn() => Activity::unifacLnGamma(new Unifac($groups, new Interaction(1)), 300.0, [1.0]));
T::check($e !== null && $e->kind === ErrorKind::InvalidInput, 'a UNIFAC model without counts');

// Good calls give the same numbers in a second call (no state).
$one = Activity::margulesLnGamma(1.0, 1.0, 0.5);
$two = Activity::margulesLnGamma(1.0, 1.0, 0.5);
T::check($one === $two && $one === [0.25, 0.25], 'margules ln gamma 1, 1, 0.5');
$r = Activity::margulesLnGammaU(new Measured(1.0, 0.1), new Measured(1.0, 0.1), new Measured(0.5, 0.0));
T::check(count($r) === 2 && same_bits($r[0]->value, 0.25) && $r[0]->stdDev > 0.0 && $r[0]->note === 0, 'uncertain result');
$r = Activity::margulesGibbsExcessU(new Measured(1.0, 0.1), new Measured(1.0, 0.1), new Measured(0.5, 0.0));
T::check($r->isAvailable() && same_bits($r->value, Activity::margulesGibbsExcess(1.0, 1.0, 0.5)), 'same bits as the plain call');
T::done('errors');
