<?php

function counter(): int
{
    static $n = 0;
    $n++;
    return $n;
}

function addTo(array &$list, $v): void
{
    $list[] = $v;
}

function grade(int $s): string
{
    switch (true) {
        case $s >= 80:
            return 'A';
        case $s >= 50:
            $g = 'C';
            break;
        default:
            $g = 'F';
    }
    return $g;
}

function fall(int $x): string
{
    $out = '';
    switch ($x) {
        case 1:
            $out .= 'one ';
        case 2:
            $out .= 'two ';
            break;
        case 3:
            $out .= 'three ';
        default:
            $out .= 'other ';
    }
    return trim($out);
}

function main(): void
{
    counter();
    counter();
    echo counter(), "\n";

    $a = [1, 2];
    $b = $a;
    $b[] = 3;
    $m = ['x' => ['y' => 1]];
    $m['x']['z'][] = 5;
    $m['x']['y'] += 10;
    echo count($a), ' ', count($b), ' ', json_encode($m), "\n";

    $list = [];
    addTo($list, 'ก');
    addTo($list, 'ข');
    echo implode(',', $list), "\n";

    echo grade(90), grade(60), grade(10), ' ', fall(1), '|', fall(2), '|', fall(3), '|', fall(9), "\n";

    $s = '';
    for ($i = 0; $i < 10; $i++) {
        if ($i % 2 === 0) {
            continue;
        }
        if ($i > 7) {
            break;
        }
        $s .= $i;
    }
    echo $s, "\n";

    $pairs = '';
    foreach ([1, 2, 3] as $i) {
        foreach (['a', 'b', 'c'] as $j) {
            if ($j === 'b') {
                continue 2;
            }
            if ($i === 3) {
                break 2;
            }
            $pairs .= "$i$j ";
        }
    }
    echo trim($pairs), "\n";

    $prices = ['a' => 10, 'b' => 20];
    foreach ($prices as $k => &$p) {
        $p = $p * 2;
    }
    unset($p);
    echo json_encode($prices), "\n";

    [$x, [$y, $z]] = [1, [2, 3]];
    ['name' => $name, 'age' => $age] = ['name' => 'ชัย', 'age' => 30];
    echo "$x$y$z $name $age\n";
    [, $second, , $fourth] = [1, 2, 3, 4];
    foreach ([['/a', 'i-a', 'ka'], ['/b', 'i-b', 'kb']] as $i => [, $icon, $key]) {
        echo "$i $icon $key $second $fourth\n";
    }

    $cfg = ['a' => null];
    $cfg['a'] ??= 'set';
    $cfg['b'] ??= 'new';
    $cfg['a'] ??= 'not again';
    echo json_encode($cfg), ' ', $cfg['zz'] ?? 'none', ' ', isset($cfg['a'], $cfg['b']) ? 'set' : 'no', ' ', empty($cfg['q']) ? 'empty' : 'full', "\n";

    $kind = fn($n) => match (true) {
        $n < 0 => 'neg',
        $n === 0 => 'zero',
        default => 'pos',
    };
    echo $kind(-5), $kind(0), $kind(5), "\n";

    $rate = 3;
    $times = function ($n) use ($rate) {
        return $n * $rate;
    };
    $rate = 100;
    echo implode(',', array_map($times, [1, 2, 3])), ' ', implode(',', array_map(fn($n) => $n + $rate, [1])), "\n";

    $rows = [['n' => 'b', 'v' => 2], ['n' => 'a', 'v' => 2], ['n' => 'c', 'v' => 1]];
    usort($rows, fn($l, $r) => $l['v'] <=> $r['v']);
    echo implode('', array_column($rows, 'n')), "\n";
    $nums = [3, 1, 2];
    sort($nums);
    $first = array_shift($nums);
    array_push($nums, 9, 10);
    echo $first, ' ', implode(',', $nums), "\n";

    $i = 5;
    $j = $i++ + ++$i;
    echo $i, ' ', $j, "\n";

    $name = 'โลก';
    $arr = ['k' => ['v' => 'ค่า']];
    echo "สวัสดี {$name} {$arr['k']['v']} $list[1]\n";
    echo compact('name', 'i')['i'], "\n";

}

main();
