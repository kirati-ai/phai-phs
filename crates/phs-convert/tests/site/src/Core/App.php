<?php

declare(strict_types=1);

namespace App\Core;

final class App
{
    private static array $config = [];

    public static function boot(?array $config): void
    {
        self::$config = $config ?? [];
    }

    public static function config(string $key): mixed
    {
        $v = self::$config;
        foreach (explode('.', $key) as $k) {
            $v = $v[$k] ?? null;
        }
        return $v;
    }

    public static function run(string $path): void
    {
        $router = new Router();
        $router->load(SITE_ROOT . '/src/Modules');
        echo json_encode(self::config('app'), JSON_UNESCAPED_UNICODE), "\n";
        echo json_encode(self::config('db')), "\n";
        echo self::config('paths.root') === SITE_ROOT ? 'root ok' : 'root?', ' ', str_ends_with(self::config('paths.data'), '/data') ? 'data ok' : 'data?', ' ', self::config('paths.max'), "\n";
        echo implode("\n", $router->list()), "\n";
        echo $router->dispatch('GET', $path), "\n";
        echo $router->dispatch('GET', '/stock/7'), "\n";
        echo t('stock.hello', ['name' => 'รุ่ง']), ' | ', t('stock.missing'), "\n";
        $files = [];
        foreach (new \RecursiveIteratorIterator(new \RecursiveDirectoryIterator(SITE_ROOT . '/src', \FilesystemIterator::SKIP_DOTS), \RecursiveIteratorIterator::SELF_FIRST) as $f) {
            $files[] = ($f->isDir() ? 'd ' : 'f ') . str_replace('\\', '/', substr($f->getPathname(), strlen(SITE_ROOT) + 1)) . ' ' . $f->getExtension();
        }
        sort($files);
        echo implode("\n", $files), "\n";
        echo var_export(is_dir(SITE_ROOT . '/src/Modules/Sales'), true), var_export(is_file(SITE_ROOT . '/src/Nope.php'), true), var_export(file_exists(SITE_ROOT . '/src/../src/helpers.php'), true), "\n";
        echo var_export(@include SITE_ROOT . '/src/nope.php', true), "\n";
        try {
            require SITE_ROOT . '/src/nope.php';
        } catch (\Error $e) {
            echo 'no file: ', get_class($e), "\n";
        }
    }
}
