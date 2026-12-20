<?php
// print_r as PHP 8.2 writes it: values, nested arrays, objects with what is not public, a
// closure, an object that holds itself, and the string given back with $return.

class Item
{
    public $name = 'ไผ่';
    protected $price = 12.5;
    public $tags = ['a', 'b' => ['x' => null]];
    public $self;
}

function main()
{
    print_r(1);
    echo "\n";
    print_r(1.5);
    echo "|";
    print_r(true);
    echo "|";
    print_r(false);
    echo "|";
    print_r(null);
    echo "|";
    print_r('ข้อความ');
    echo "\n";
    print_r([]);
    print_r([1, 'two' => [2, [3]], 4 => 0.1 + 0.2, -1 => false]);
    $i = new Item();
    $i->self = $i;
    print_r($i);
    echo "\n";
    print_r(function () {
    });
    $s = print_r(['k' => 'v'], true);
    var_dump($s);
    var_dump(print_r('x'));
}

main();
