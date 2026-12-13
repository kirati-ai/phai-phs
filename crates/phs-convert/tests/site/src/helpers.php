<?php

declare(strict_types=1);

function t(string $key, array $args = []): string
{
    return App\Core\Lang::get($key, $args);
}

if (!function_exists('e')) {
    function e(mixed $v): string
    {
        return htmlspecialchars((string) $v, ENT_QUOTES);
    }
}
