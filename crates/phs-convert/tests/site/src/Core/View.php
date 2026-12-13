<?php

declare(strict_types=1);

namespace App\Core;

final class View
{
    public static function render(string $template, array $data = []): string
    {
        $relative = "views/$template.php";
        $path = SITE_ROOT . '/' . $relative;
        $title = 'kept';
        extract($data, EXTR_SKIP);
        ob_start();
        require $path;
        return (string) ob_get_clean() . "[$title:" . ($made ?? '-') . ']';
    }
}
