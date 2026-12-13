<?php

declare(strict_types=1);

namespace App\Core;

use ReflectionAttribute;
use ReflectionClass;
use ReflectionMethod;

final class Router
{
    private array $routes = [];

    public function load(string $dir): void
    {
        $files = new \RecursiveIteratorIterator(new \RecursiveDirectoryIterator($dir, \FilesystemIterator::SKIP_DOTS));
        $found = [];
        foreach ($files as $file) {
            $name = $file->getFilename();
            if (!str_ends_with($name, 'Controller.php')) {
                continue;
            }
            $relative = substr($file->getPathname(), strlen($dir) + 1, -4);
            $found[] = 'App\\Modules\\' . str_replace(['/', '\\'], '\\', $relative);
        }
        sort($found);
        foreach ($found as $class) {
            foreach ((new ReflectionClass($class))->getMethods(ReflectionMethod::IS_PUBLIC) as $m) {
                foreach ($m->getAttributes(Get::class, ReflectionAttribute::IS_INSTANCEOF) as $a) {
                    $this->routes[] = ['path' => $a->newInstance()->path, 'class' => $class, 'action' => $m->getName()];
                }
            }
        }
    }

    public function list(): array
    {
        return array_map(fn($r) => "{$r['path']} {$r['class']}::{$r['action']}", $this->routes);
    }

    public function dispatch(string $method, string $path): string
    {
        foreach ($this->routes as $r) {
            $re = '#^' . preg_replace('#\{(\w+)\}#', '(?P<$1>[^/]+)', $r['path']) . '$#';
            if (preg_match($re, $path, $m)) {
                $args = array_filter($m, 'is_string', ARRAY_FILTER_USE_KEY);
                return (string) (new $r['class']())->{$r['action']}(...$args);
            }
        }
        return '404';
    }
}
