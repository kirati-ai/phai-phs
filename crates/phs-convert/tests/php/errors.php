<?php

class Base
{
    protected array $log = [];

    public function hello(string $who): string
    {
        $this->log[] = "base:$who";
        return "สวัสดี $who";
    }

    public function log(): string
    {
        return implode(',', $this->log);
    }

    public function take(array &$into, int $n): int
    {
        for ($i = 0; $i < $n; $i++) {
            $into[] = $i;
        }
        return count($into);
    }
}

class Child extends Base
{
    public function hello(string $who): string
    {
        $this->log[] = "child:$who";
        return parent::hello(strtoupper($who)) . '!';
    }
}

function check(int $n): int
{
    if ($n < 0) {
        throw new InvalidArgumentException("ติดลบ $n");
    }
    return $n * 2;
}

function main(): void
{
    try {
        $out = array_map(fn($n) => check($n), [1, -2, 3]);
        echo "not here\n";
    } catch (InvalidArgumentException $e) {
        echo 'map: ', $e->getMessage(), "\n";
    }

    $done = [];
    foreach ([1, -1, 2, -3, 4] as $n) {
        try {
            $done[] = check($n);
        } catch (Exception $e) {
            $done[] = 'x';
            continue;
        }
        $done[] = '.';
    }
    echo implode(' ', $done), "\n";

    $steps = [];
    try {
        try {
            $steps[] = 'try';
            check(-9);
        } catch (InvalidArgumentException $e) {
            $steps[] = 'catch';
            throw new RuntimeException('again: ' . $e->getMessage(), 0, $e);
        } finally {
            $steps[] = 'finally';
        }
    } catch (RuntimeException $e) {
        $steps[] = $e->getMessage() . ' / ' . get_class($e->getPrevious());
    }
    echo implode(' > ', $steps), "\n";

    $c = new Child();
    echo $c->hello('ana'), ' ', $c->log(), "\n";
    try {
        $c->nothing();
    } catch (Error $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
    try {
        $x = null;
        $x->name();
    } catch (\Throwable $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }

    $into = ['a'];
    $n = $c->take($into, 3);
    echo $n, ' ', implode('', $into), "\n";

    $m = 0;
    $r = match ($m) {
        0, 1 => 'small',
        default => 'big',
    };
    try {
        echo $r, ' ', match ($m + 5) { 1 => 'one' }, "\n";
    } catch (\UnhandledMatchError $e) {
        echo "\n", get_class($e), "\n";
    }
}

main();
