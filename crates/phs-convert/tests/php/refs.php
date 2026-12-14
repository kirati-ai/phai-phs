<?php
// A closure's use (&$x), and a return inside try ... finally: checked against php 8.2.

function counter(): int
{
    $n = 0;
    $inc = function () use (&$n) { $n++; };
    $inc();
    $inc();
    $n += 10;
    $inc();
    return $n;
}

function errors(): array
{
    $errors = [];
    $add = function (string $field, string $why) use (&$errors): void {
        $errors[$field][] = $why;
    };
    $add('name', 'empty');
    $add('name', 'short');
    $add('qty', 'not a number');
    return $errors;
}

/** A tree walked by a closure that calls itself (as Phai ERP's Bom does). */
function tree(): array
{
    $root = ['n' => 'shelf', 'c' => [['n' => 'leg', 'c' => [['n' => 'bolt']]], ['n' => 'board']]];
    $out = [];
    $level = 0;
    $walk = function (array $node, int $depth) use (&$walk, &$out, &$level): void {
        $out[] = str_repeat('-', $depth) . $node['n'];
        $level = max($level, $depth);
        foreach ($node['c'] ?? [] as $c) {
            $walk($c, $depth + 1);
        }
    };
    $walk($root, 0);
    return [$out, $level];
}

function seen_after(): string
{
    $x = 1;
    $y = 1;
    $byRef = function () use (&$x) { return $x; };
    $byValue = function () use ($y) { return $y; };
    $x = 5;
    $y = 9;
    return $byRef() . ' ' . $byValue();
}

function into_param(array &$list): void
{
    $put = function ($v) use (&$list) { $list[] = $v; };
    $put('a');
    $put('b');
}

function nested(): int
{
    $total = 0;
    $outer = function (array $rows) use (&$total) {
        $sub = 0;
        $inner = function ($v) use (&$sub) { $sub += $v; };
        array_map($inner, $rows);
        $total += $sub;
        return $sub;
    };
    $outer([1, 2, 3]);
    $outer([10]);
    return $total;
}

function walk_sum(): int
{
    $sum = 0;
    $a = [1, 2, 3, 4];
    array_walk($a, function ($v) use (&$sum) { $sum += $v; });
    return $sum;
}

// ---- return inside try ... finally

function plain(): string
{
    try {
        return 'body';
    } finally {
        echo '[finally] ';
    }
}

function two_deep(): int
{
    try {
        try {
            return 1;
        } finally {
            echo '[inner] ';
        }
    } finally {
        echo '[outer] ';
    }
}

function from_catch(): string
{
    try {
        throw new RuntimeException('x');
    } catch (RuntimeException $e) {
        return 'caught ' . $e->getMessage();
    } finally {
        echo '[after catch] ';
    }
}

function finally_wins(): string
{
    try {
        return 'try';
    } finally {
        return 'finally';
    }
}

function in_loop(): int
{
    foreach ([1, 2, 3] as $i) {
        try {
            if ($i === 2) {
                return $i * 100;
            }
        } finally {
            echo "[loop $i] ";
        }
    }
    return -1;
}

function cleaned(): string
{
    $log = [];
    $run = function () use (&$log): string {
        $log[] = 'open';
        try {
            return 'made';
        } finally {
            $log[] = 'closed';
        }
    };
    $r = $run();
    return $r . ' ' . implode(',', $log);
}

function no_return(): string
{
    $s = 'a';
    try {
        $s .= 'b';
    } finally {
        $s .= 'c';
    }
    return $s;
}

function thrown_through(): string
{
    try {
        try {
            throw new LogicException('deep');
        } finally {
            echo '[cleanup] ';
        }
    } catch (LogicException $e) {
        return $e->getMessage();
    }
}


// ---- $h = &$a[$k]: one name for an element (as Phai ERP's petty cash and PDF writer do)

final class Maps
{
    private array $maps = [];

    public function put(int $id, int $num, int $to): bool
    {
        $map = &$this->maps[$id];
        if (isset($map[$num])) {
            return false;
        }
        $map[$num] = $to;
        return true;
    }

    public function all(): array
    {
        return $this->maps;
    }
}

function holders(): array
{
    $holders = ['A' => ['closing' => 0.0, 'in' => 0.0, 'out' => 0.0], 'B' => ['closing' => 5.0, 'in' => 0.0, 'out' => 0.0]];
    $rows = [['holder' => 'A', 'amt' => '10'], ['holder' => 'B', 'amt' => '-2.5'], ['holder' => 'A', 'amt' => '-4']];
    foreach ($rows as &$r) {
        $h = &$holders[$r['holder']];
        $r['amt'] = (float) $r['amt'];
        $h['closing'] = round($h['closing'] + $r['amt'], 2);
        $r['amt'] > 0 ? $h['in'] += $r['amt'] : $h['out'] -= $r['amt'];
        $r['bal'] = $h['closing'];
        unset($h);
    }
    unset($r);
    $made = [];
    $m = &$made['new'];
    $m[] = 1;
    $m = 'whole';
    return [$holders, $rows, $made];
}

function branch(bool $take): string
{
    $a = ['x' => 'old'];
    $h = 'plain';
    if ($take) {
        $h = &$a['x'];
        $h = 'through';
    }
    return $a['x'];
}

function main(): void
{
    echo counter(), "\n";
    echo json_encode(errors()), "\n";
    echo json_encode(tree()), "\n";
    echo seen_after(), "\n";
    $l = ['0'];
    into_param($l);
    echo implode(',', $l), "\n";
    echo nested(), "\n";
    echo walk_sum(), "\n";
    echo plain(), "\n";
    echo two_deep(), "\n";
    echo from_catch(), "\n";
    echo finally_wins(), "\n";
    echo in_loop(), "\n";
    echo cleaned(), "\n";
    echo no_return(), "\n";
    echo thrown_through(), "\n";
    $m = new Maps();
    echo json_encode([$m->put(7, 1, 10), $m->put(7, 1, 11), $m->put(7, 2, 12), $m->put(8, 1, 13)]), json_encode($m->all()), "\n";
    echo json_encode(holders()), "\n";
    echo branch(true), ' ', branch(false), "\n";
}

main();
