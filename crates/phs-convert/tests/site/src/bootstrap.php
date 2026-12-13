<?php

declare(strict_types=1);

require __DIR__ . '/autoload.php';
require_once __DIR__ . '/autoload.php';

$configFile = SITE_ROOT . '/config.php';
App\Core\App::boot(is_file($configFile) ? require $configFile : null);
