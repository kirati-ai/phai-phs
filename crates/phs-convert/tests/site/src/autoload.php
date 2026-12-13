<?php

declare(strict_types=1);

defined('SITE_ROOT') || define('SITE_ROOT', dirname(__DIR__));

spl_autoload_register(function (string $class): void {
    if (!str_starts_with($class, 'App\\')) {
        return;
    }
    $file = SITE_ROOT . '/src/' . str_replace('\\', '/', substr($class, 4)) . '.php';
    if (is_file($file)) {
        require $file;
    }
});

require SITE_ROOT . '/src/helpers.php';
