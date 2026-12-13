<?php

declare(strict_types=1);

namespace App\Core;

final class Lang
{
    private static array $loaded = [];

    public static function get(string $key, array $args = []): string
    {
        [$group, $item] = explode('.', $key, 2);
        $text = self::group('th', $group)[$item] ?? $key;
        foreach ($args as $k => $v) {
            $text = str_replace(':' . $k, (string) $v, $text);
        }
        return $text;
    }

    public static function group(string $locale, string $group): array
    {
        $id = "$locale/$group";
        if (!isset(self::$loaded[$id])) {
            $file = SITE_ROOT . "/lang/$locale/" . preg_replace('/[^a-z_]/i', '', $group) . '.php';
            self::$loaded[$id] = is_file($file) ? require $file : [];
        }
        return self::$loaded[$id];
    }
}
