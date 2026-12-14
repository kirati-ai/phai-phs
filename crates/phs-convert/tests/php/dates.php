<?php
// Dates through the converter: every answer here fixed (no "now"), checked against php 8.2.

function show(string $label, $v): void
{
    if ($v instanceof DateTimeInterface) {
        $v = $v->format('Y-m-d H:i:s.u P e');
    }
    echo $label, ': ', var_export($v, true), "\n";
}

function main(): void
{
    date_default_timezone_set('Asia/Bangkok');
    $base = 1765591200; // 2025-12-13 09:00:00 +07:00
    foreach (['2026-12-13', '2026-12-13 10:30', '2026-12-13T10:30:00+00:00', '2026-12-13 10:30:00.5', '@86400', 'today', 'midnight',
        'noon', 'tomorrow', 'yesterday', '+1 day', '-1 month', '+1 week 2 days', 'next month', 'last year', 'first day of next month',
        'last day of this month', 'last day of february 2024', '2026-01-31 +1 month', '13-12-2026', '12/13/2026', '13 December 2026',
        'December 13, 2026', '10:30pm', '3 days ago', 'garbage', '2026-13-01', '2026-12', '2026-12-13 10:00Z', '+2 hours 30 minutes'] as $t) {
        $r = strtotime($t, $base);
        show("strtotime($t)", $r === false ? false : date('Y-m-d H:i:s', $r));
    }
    // days of the week (php.net "Relative Formats"), from a Saturday, a Sunday morning and a Monday afternoon
    foreach ([$base, 1765674000, 1765789200] as $b) {
        foreach (['monday', 'mon', 'sat', 'this saturday', 'next saturday', 'last saturday', 'previous friday', 'next mon', 'sunday',
            'monday this week', 'sunday this week', 'monday next week', 'friday last week', '+1 monday', '+2 sat', '-1 sat', '0 sunday',
            '2 tuesday', 'wednesday 10:00', 'monday noon', 'today monday', 'monday 2026-12-20', 'first monday of next month',
            'second friday of january 2026', 'last sunday of this month', 'monday 10:00 next week', 'tues', 'thurs', 'MONDAY'] as $t) {
            $r = strtotime($t, $b);
            show(date('D', $b) . " strtotime($t)", $r === false ? false : date('D Y-m-d H:i:s', $r));
        }
    }

    $d = new DateTimeImmutable('2024-01-31');
    show('immutable +1 month', $d->modify('+1 month'));
    show('immutable stays', $d);
    $m = new DateTime('2026-01-01 08:00');
    $m->modify('+1 day');
    show('mutable changed', $m);
    show('createFromFormat !Y-m-d', DateTime::createFromFormat('!Y-m-d', '2026-02-30'));
    show('createFromFormat back', DateTime::createFromFormat('!Y-m-d', '2026-02-30')->format('Y-m-d') === '2026-02-30');
    show('createFromFormat bad', DateTime::createFromFormat('!Y-m-d', 'x'));
    show('createFromFormat trailing', DateTime::createFromFormat('!Y-m-d', '2026-01-01x'));
    show('createFromFormat time', DateTimeImmutable::createFromFormat('Y-m-d H:i', '2026-12-13 10:30')->format('Y-m-d H:i:s'));
    show('createFromFormat d/m/Y', DateTimeImmutable::createFromFormat('!d/m/Y', '13/12/2026'));
    show('createFromFormat class', get_class(DateTimeImmutable::createFromFormat('!Y', '2026')));
    $a = new DateTimeImmutable('2026-01-01');
    $b = new DateTimeImmutable('2026-03-15 06:00');
    $iv = $a->diff($b);
    show('diff', [$iv->y, $iv->m, $iv->d, $iv->h, $iv->i, $iv->s, $iv->invert, $iv->days]);
    show('diff format', $iv->format('%R%a days, %m month %d day %H:%I'));
    $iv = $b->diff($a);
    show('diff back', [$iv->m, $iv->d, $iv->invert, $iv->days, $iv->format('%R%a')]);
    $iv = (new DateTimeImmutable('2026-01-31'))->diff(new DateTimeImmutable('2026-03-01'));
    show('diff month end', [$iv->m, $iv->d, $iv->days]);
    $days = fn (string $from, string $to) => (int) (new \DateTimeImmutable($from))->diff(new \DateTimeImmutable($to))->days;
    show('Mrp days', $days('2026-12-01', '2027-01-15'));
    $x = new DateTimeImmutable('2026-12-13 10:20:30');
    foreach (['Y-m-d\TH:i:sP', 'c', 'U', 'e T P O', 'YmdHis', 'D, d M Y', 'l jS F y, g:i a', 'N w z t L', DateTimeInterface::ATOM] as $f) {
        show("format $f", $x->format($f));
    }
    show('utc', new DateTimeImmutable('2026-12-13 10:00', new DateTimeZone('UTC')));
    show('to utc', $x->setTimezone(new DateTimeZone('UTC')));
    show('zone name', $x->getTimezone()->getName());
    show('setTime', $x->setTime(23, 59, 59));
    show('setDate', $x->setDate(2027, 2, 29));
    show('getTimestamp', $x->getTimestamp());
    show('add', $x->add(new DateInterval('P1M2DT3H')));
    show('sub', $x->sub(new DateInterval('P1Y')));
    show('P2W', (new DateInterval('P2W'))->d);
    try {
        new DateTimeImmutable('not a date');
    } catch (Exception $e) {
        show('bad date', get_class($e));
    }
    try {
        new DateTimeZone('Mars/Base');
    } catch (Exception $e) {
        show('bad zone', $e->getMessage());
    }
    show('gmdate', gmdate('Y-m-d H:i', 0));
    show('date', date('Y-m-d H:i', 0));
    show('mktime', mktime(0, 0, 0, 13, 1, 2026));
}

main();
