<?php

declare(strict_types=1);

// the front controller's top level is PHP's global scope: a function's `global $base` reads it
$base = '/shop/';
function asset(string $f): string
{
    global $base;
    return $base . 'assets/' . $f;
}
echo asset('site.css'), "\n";
$base = '/';
echo asset('app.js'), "\n";

require dirname(__DIR__) . '/src/bootstrap.php';

App\Core\App::run($argv[1] ?? '/api/uoms');
