<?php
// PHP's functions through the converter (preg_* writing into $m, by-reference ones, those that
// throw, bytes): every answer checked against php 8.2.

function digits(string $tax): string
{
    return preg_replace('/\D/', '', $tax);
}

function main(): void
{
    if (preg_match('/^(?<y>\d{4})-(0[1-9]|1[0-2])$/D', '2026-12', $m)) {
        echo 'month ', $m['y'], ' ', $m[2], ' ', count($m), "\n";
    }
    echo preg_match('/\p{Thai}/u', 'abc') ? 'thai' : 'no thai', "\n";
    $n = preg_match_all('/(\d+)\s+(\d+)\s+obj\b/', "1 0 obj\n22 0 obj 5 1 objx", $all, PREG_SET_ORDER);
    echo $n, ' ', json_encode($all), "\n";
    echo preg_replace('/(\w+) (\w+)/', '$2 ${1}', 'hello world', -1, $count), ' ', $count, "\n";
    echo preg_replace_callback('/\d+/', fn ($x) => $x[0] * 2, 'a1 b22 c333'), "\n";
    echo json_encode(preg_split('/\s*[(,]/u', 'decimal(12, 2)')), "\n";
    echo preg_quote('a.b*c?', '/'), ' ', digits('0-1055-12345-67-8'), "\n";
    $parts = [];
    parse_str('a=1&b[]=2&b[]=3&c[x]=ไทย', $parts);
    echo json_encode($parts, JSON_UNESCAPED_UNICODE), "\n";
    $list = [1, 2, 3];
    array_walk($list, function (&$v, $k, $mul) {
        $v = $v * $mul + $k;
    }, 10);
    echo implode(',', $list), "\n";
    echo hash('sha256', 'abc'), "\n", hash_hmac('sha256', 'data', 'key'), "\n", md5('ภาษาไผ่'), ' ', sha1(''), ' ', crc32('phai'), "\n";
    $raw = pack('NN', 258, 4294967295) . pack('nC', 515, 7);
    echo strlen($raw), ' ', bin2hex($raw), ' ', json_encode(unpack('Na/Nb/nc/Cd', $raw)), "\n";
    $b = base64_encode($raw);
    echo $b, ' ', base64_decode($b) === $raw ? 'same' : 'differs', ' ', ord($raw[7]), "\n";
    echo intdiv(17, 5), ' ', addcslashes("a'b\n", "'\n"), ' ', strcmp('a', 'b'), ' ', hexdec('ff'), "\n";
    try {
        echo intdiv(1, 0);
    } catch (DivisionByZeroError $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
    try {
        hash('nope', 'x');
    } catch (ValueError $e) {
        echo get_class($e), "\n";
    }
    $h = password_hash('secret', PASSWORD_DEFAULT);
    echo strlen($h), ' ', password_verify('secret', $h) ? 'ok' : 'bad', ' ', password_verify('Secret', $h) ? 'ok' : 'bad', "\n";
    echo strlen(random_bytes(16)), ' ', strlen(bin2hex(random_bytes(24))), "\n";
    echo var_export(['a' => 1.5, 'b' => [true, null]], true), "\n";
    echo json_encode([filter_var('a@b.co', FILTER_VALIDATE_EMAIL), filter_var('x', FILTER_VALIDATE_EMAIL), filter_var('yes', FILTER_VALIDATE_BOOL)]), "\n";
    echo version_compare('8.2.12', '8.1', '>=') ? 'newer' : 'older', ' ', json_encode(parse_url('https://phai.monrak.net:8443/a?x=1')), "\n";
    $dir = sys_get_temp_dir() . '/phs-functions-' . getmypid_or_zero();
    if (!is_dir($dir)) {
        mkdir($dir, 0775, true);
    }
    file_put_contents($dir . '/a.bin', $raw, LOCK_EX);
    echo is_file($dir . '/a.bin') ? 'file' : 'none', ' ', filesize($dir . '/a.bin'), ' ', file_get_contents($dir . '/a.bin') === $raw ? 'same' : 'differs', ' ', basename($dir . '/a.bin', '.bin'), "\n";
    foreach (glob($dir . '/*.bin') as $f) {
        unlink($f);
    }
    rmdir($dir);
    echo is_dir($dir) ? 'left' : 'gone', "\n";
    echo str_pad(digits('12'), 5, '0', STR_PAD_LEFT), ' ', ucwords('hello world'), ' ', json_encode(str_getcsv('a,"b,c",d')), "\n";
}

function getmypid_or_zero(): int
{
    return 7;
}

main();
