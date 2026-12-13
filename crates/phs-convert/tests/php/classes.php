<?php
declare(strict_types=1);

namespace Shop\Core;

use InvalidArgumentException;
use RuntimeException;

interface HasName
{
    public function name(): string;
}

class NotFound extends RuntimeException
{
    public function __construct(string $what, private string $kind = 'item')
    {
        parent::__construct("ไม่พบ $what", 404);
    }

    public function kind(): string
    {
        return $this->kind;
    }
}

abstract class Model implements HasName
{
    public const TABLE = 'models';
    protected static int $made = 0;
    protected array $data = [];

    public function __construct(array $data = [])
    {
        $this->data = $data;
        static::$made++;
    }

    public static function make(array $data): static
    {
        return new static($data);
    }

    public static function made(): int
    {
        return static::$made;
    }

    public function get(string $k, $default = null)
    {
        return $this->data[$k] ?? $default;
    }

    public function set(string $k, $v): static
    {
        $this->data[$k] = $v;
        return $this;
    }

    public function table(): string
    {
        return static::TABLE;
    }

    public function __toString(): string
    {
        return static::class . '#' . ($this->data['id'] ?? '?');
    }
}

class Product extends Model
{
    public const TABLE = 'products';
    private ?Product $parent = null;

    public function name(): string
    {
        return (string) $this->get('name', 'ไม่มีชื่อ');
    }

    public function withParent(Product $p): self
    {
        $c = clone $this;
        $c->parent = $p;
        return $c;
    }

    public function parentName(): ?string
    {
        return $this->parent?->name();
    }
}

function find(array $rows, int $id): array
{
    foreach ($rows as $r) {
        if ($r['id'] === $id) {
            return $r;
        }
    }
    throw new NotFound("แถว $id", 'row');
}

function main(): void
{
    $p = Product::make(['id' => 7, 'name' => 'ปากกา']);
    $q = $p;
    $q->set('price', 12.5);
    echo $p->get('price'), "\n";
    echo $p->name(), ' ', $p->table(), ' ', Product::TABLE, ' ', Model::TABLE, "\n";
    echo $p, "\n";
    $c = $p->withParent(Product::make(['name' => 'กล่อง']));
    echo $c->parentName() ?? 'none', ' ', $p->parentName() ?? 'none', "\n";
    echo Model::made(), ' ', Product::made(), "\n";
    echo $p instanceof HasName ? 'yes' : 'no', ' ', $p instanceof NotFound ? 'yes' : 'no', "\n";
    echo get_class($p), ' ', $p::class, "\n";
    try {
        find([['id' => 1]], 2);
    } catch (InvalidArgumentException $e) {
        echo "wrong\n";
    } catch (NotFound $e) {
        echo $e->getMessage(), ' ', $e->getCode(), ' ', $e->kind(), "\n";
    } finally {
        echo "finally\n";
    }
    try {
        try {
            throw new RuntimeException('ใน');
        } finally {
            echo "inner finally\n";
        }
    } catch (\Exception $e) {
        echo 'caught ', $e->getMessage(), "\n";
    }
    echo json_encode(['p' => $p->get('name'), 'n' => Model::made()], JSON_UNESCAPED_UNICODE), "\n";
}

main();
