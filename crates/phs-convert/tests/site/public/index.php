<?php

declare(strict_types=1);

require dirname(__DIR__) . '/src/bootstrap.php';

App\Core\App::run($argv[1] ?? '/api/uoms');
