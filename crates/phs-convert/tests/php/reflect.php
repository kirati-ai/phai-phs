<?php
declare(strict_types=1);

// Reflection as Phai ERP's Router and Validator read routes and forms (phs php/reflect.rs).

namespace App\Routing;

use Attribute;

#[Attribute(Attribute::TARGET_METHOD | Attribute::IS_REPEATABLE)]
class Route
{
    public function __construct(public string $method, public string $path, public ?string $name = null)
    {
    }
}

#[Attribute(Attribute::TARGET_METHOD)]
final class Get extends Route
{
    public function __construct(string $path, ?string $name = null)
    {
        parent::__construct('GET', $path, $name);
    }
}

#[Attribute(Attribute::TARGET_METHOD)]
final class Post extends Route
{
    public function __construct(string $path)
    {
        parent::__construct('POST', $path);
    }
}

#[Attribute(Attribute::TARGET_CLASS)]
final class Program
{
    public function __construct(public string $code, public array $roles = [])
    {
    }
}

namespace App\Rules;

use Attribute;

interface Rule
{
    public function check(mixed $value): ?string;
}

#[Attribute(Attribute::TARGET_PARAMETER)]
final class Length implements Rule
{
    public function __construct(private int $min = 0, private int $max = PHP_INT_MAX)
    {
    }

    public function check(mixed $value): ?string
    {
        $n = mb_strlen((string) $value);
        return $n < $this->min || $n > $this->max ? "ยาว {$this->min}-{$this->max} ตัว" : null;
    }
}

namespace App\Modules;

use App\Routing\Get;
use App\Routing\Post;
use App\Routing\Program;
use App\Routing\Route;
use App\Rules\Length;

final class Request
{
    public function __construct(public array $query = [])
    {
    }
}

final class UomForm
{
    public function __construct(
        #[Length(1, 10)] public string $code,
        #[Length(max: 5)] public string $name,
        public int $factor = 1,
        public ?string $note = null,
        public bool $active = true,
    ) {
    }
}

#[Program('ic', roles: ['admin', 'stock'])]
final class UomController
{
    public function __construct(private string $who = 'nobody')
    {
    }

    #[Get('/api/uoms', name: 'uoms')]
    public function index(Request $req): array
    {
        return ['who' => $this->who, 'q' => $req->query['q'] ?? ''];
    }

    #[Get('/api/uoms/{id}')]
    public function show(int $id, Request $req, string $fmt = 'json'): string
    {
        return "uom $id as $fmt";
    }

    #[Post('/api/uoms')]
    #[Route('PUT', '/api/uoms')]
    public function save(Request $req): string
    {
        return 'saved';
    }

    public static function make(): self
    {
        return new self('static');
    }

    private function secret(): void
    {
    }

    protected function inner(): void
    {
    }
}

namespace App;

use App\Routing\Route;
use App\Rules\Rule;
use ReflectionClass;
use ReflectionException;
use ReflectionMethod;
use ReflectionNamedType;

function routes(string $class): array
{
    $out = [];
    $rc = new ReflectionClass($class);
    foreach ($rc->getMethods(ReflectionMethod::IS_PUBLIC) as $m) {
        foreach ($m->getAttributes(Route::class, \ReflectionAttribute::IS_INSTANCEOF) as $attr) {
            $r = $attr->newInstance();
            $out[] = sprintf('%s %s -> %s::%s (%s)', $r->method, $r->path, $rc->getShortName(), $m->getName(), $r->name ?? '-');
        }
    }
    return $out;
}

function call(string $class, string $method, array $named): mixed
{
    $m = new ReflectionMethod($class, $method);
    $args = [];
    foreach ($m->getParameters() as $p) {
        $type = $p->getType();
        $t = $type instanceof ReflectionNamedType ? $type->getName() : 'mixed';
        if (array_key_exists($p->getName(), $named)) {
            $v = $named[$p->getName()];
            $args[] = $t === 'int' ? (int) $v : $v;
        } elseif (!$type->isBuiltin()) {
            $args[] = new $t(['q' => 'kg']);
        } elseif ($p->isDefaultValueAvailable()) {
            $args[] = $p->getDefaultValue();
        } else {
            $args[] = null;
        }
    }
    $obj = $m->isStatic() ? null : new $class('admin');
    return $m->invokeArgs($obj, $args);
}

function make(string $class, array $data): array
{
    $ctor = (new ReflectionClass($class))->getConstructor();
    $args = [];
    $errors = [];
    foreach ($ctor?->getParameters() ?? [] as $param) {
        $name = $param->getName();
        $type = $param->getType();
        $line = sprintf(
            '%d %s: %s%s builtin=%s null=%s optional=%s',
            $param->getPosition(),
            $name,
            $type instanceof ReflectionNamedType ? $type->getName() : 'mixed',
            $param->isDefaultValueAvailable() ? ' = ' . var_export($param->getDefaultValue(), true) : '',
            var_export($type->isBuiltin(), true),
            var_export($param->allowsNull(), true),
            var_export($param->isOptional(), true),
        );
        echo "  $line\n";
        $value = $data[$name] ?? ($param->isDefaultValueAvailable() ? $param->getDefaultValue() : null);
        foreach ($param->getAttributes() as $attr) {
            $rule = $attr->newInstance();
            if ($rule instanceof Rule && ($e = $rule->check($value)) !== null) {
                $errors[$name] = $e;
            }
            echo '  ' . $attr->getName() . ' ' . json_encode($attr->getArguments()) . "\n";
        }
        $args[$name] = $value;
    }
    if ($errors) {
        return ['errors' => $errors];
    }
    return ['made' => get_object_vars(new $class(...$args))];
}

function main(): void
{
    $c = Modules\UomController::class;
    echo implode("\n", routes($c)), "\n";
    echo json_encode(call($c, 'index', [])), "\n";
    echo call($c, 'show', ['id' => '42']), "\n";
    echo json_encode(call($c, 'make', [])), "\n";

    $rc = new ReflectionClass($c);
    echo $rc->getName(), ' | ', $rc->getShortName(), ' | ', $rc->getNamespaceName(), "\n";
    foreach ($rc->getAttributes() as $a) {
        echo $a->getName(), ' ', json_encode($a->getArguments()), ' ', json_encode((array) $a->newInstance()), "\n";
    }
    $names = array_map(fn($m) => $m->getName(), $rc->getMethods());
    echo implode(',', $names), "\n";
    echo implode(',', array_map(fn($m) => $m->name, $rc->getMethods(ReflectionMethod::IS_STATIC))), "\n";
    echo implode(',', array_map(fn($m) => $m->name, $rc->getMethods(ReflectionMethod::IS_PRIVATE | ReflectionMethod::IS_PROTECTED))), "\n";
    $show = $rc->getMethod('show');
    echo $show->getNumberOfParameters(), ' ', $show->getNumberOfRequiredParameters(), ' ', $show->getDeclaringClass()->getName(), ' ', $show->class, "\n";
    echo var_export($rc->hasMethod('INDEX'), true), ' ', var_export($rc->hasMethod('nope'), true), ' ', var_export($rc->isInstantiable(), true), "\n";
    echo var_export($rc->isSubclassOf(Routing\Route::class), true), ' ', var_export((new ReflectionClass(Routing\Get::class))->isSubclassOf(Routing\Route::class), true), "\n";
    echo var_export((new ReflectionClass(Routing\Get::class))->getParentClass()->getName(), true), ' ', var_export($rc->getParentClass(), true), "\n";
    echo var_export((new ReflectionClass(Rules\Length::class))->implementsInterface(Rules\Rule::class), true), "\n";
    $bare = $rc->newInstanceWithoutConstructor();
    echo get_class($bare), "\n";
    echo json_encode($rc->newInstanceArgs(['who' => 'named'])->index(new Modules\Request())), "\n";

    echo "valid:\n";
    echo json_encode(make(Modules\UomForm::class, ['code' => 'KG', 'name' => 'กิโล', 'factor' => 1000]), JSON_UNESCAPED_UNICODE), "\n";
    echo "invalid:\n";
    echo json_encode(make(Modules\UomForm::class, ['code' => '', 'name' => 'กิโลกรัมมม']), JSON_UNESCAPED_UNICODE), "\n";

    foreach (['App\Nope', 'show2'] as $i => $what) {
        try {
            $i === 0 ? new ReflectionClass($what) : new ReflectionMethod($c, $what);
        } catch (ReflectionException $e) {
            echo get_class($e), ': ', $e->getMessage(), "\n";
        }
    }
    try {
        (new ReflectionMethod($c, 'show'))->getParameters()[1]->getDefaultValue();
    } catch (ReflectionException $e) {
        echo 'no default: ', get_class($e), "\n";
    }
}
