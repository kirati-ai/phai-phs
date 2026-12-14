<?php
// proc_open and its pipes, and ZipArchive: checked against php 8.2. The commands are ones every
// system's shell has (echo, exit, sort), so the same file runs on Windows and Linux.

function run($cmd, string $input = ''): array
{
    $p = proc_open($cmd, [['pipe', 'r'], ['pipe', 'w'], ['pipe', 'w']], $pipes);
    if (!is_resource($p)) {
        return ['not started'];
    }
    $open = is_resource($pipes[1]);
    if ($input !== '') {
        fwrite($pipes[0], $input);
    }
    fclose($pipes[0]);
    $out = stream_get_contents($pipes[1]);
    $err = stream_get_contents($pipes[2]);
    $eof = feof($pipes[1]);
    fclose($pipes[1]);
    fclose($pipes[2]);
    $closed = is_resource($pipes[1]);
    $code = proc_close($p);
    $clean = fn (string $s) => trim(str_replace("\r", '', $s));
    return [$clean($out), $clean($err), $code, count($pipes), $open, $closed, $eof, is_object($p)];
}

function lines(): array
{
    $p = proc_open('sort', [['pipe', 'r'], ['pipe', 'w'], ['pipe', 'w']], $pipes);
    fwrite($pipes[0], "pear\napple\nfig\n");
    fclose($pipes[0]);
    $got = [];
    while (($l = fgets($pipes[1])) !== false) {
        $got[] = rtrim($l, "\r\n");
    }
    $end = feof($pipes[1]);
    fclose($pipes[1]);
    fclose($pipes[2]);
    proc_close($p);
    return [$got, $end];
}

function to_file(string $dir): string
{
    $p = proc_open('echo into a file', [['pipe', 'r'], ['file', "$dir/out.txt", 'w'], ['pipe', 'w']], $pipes);
    fclose($pipes[0]);
    fclose($pipes[2]);
    proc_close($p);
    $got = trim(str_replace("\r", '', file_get_contents("$dir/out.txt")));
    return $got . ' ' . json_encode(array_keys($pipes));
}

function zips(string $dir): array
{
    $f = "$dir/a.zip";
    $z = new ZipArchive();
    $out = [];
    $out[] = $z->open($f);
    $out[] = $z->open($f, ZipArchive::CREATE);
    $big = str_repeat("ภาษาไผ่ line\n", 500);
    $out[] = $z->addFromString('one.txt', 'hello');
    $out[] = $z->addFromString('ไทย/สอง.xml', $big);
    $out[] = $z->addFromString('one.txt', 'hello again');
    $out[] = $z->numFiles;
    $out[] = $z->count();
    $out[] = $z->close();
    $out[] = filesize($f) < strlen($big);

    $r = new ZipArchive();
    $out[] = $r->open($f);
    $out[] = $r->numFiles;
    $out[] = $r->getFromName('one.txt');
    $out[] = $r->getFromName('ไทย/สอง.xml') === $big;
    $out[] = $r->getFromName('none');
    $out[] = $r->getNameIndex(1);
    $out[] = $r->locateName('one.txt');
    $out[] = $r->addFromString('three.txt', '3');
    $out[] = $r->deleteName('one.txt');
    $out[] = $r->close();

    $again = new ZipArchive();
    $again->open($f);
    $names = [];
    for ($i = 0; $i < $again->numFiles; $i++) {
        $names[] = $again->getNameIndex($i);
    }
    $out[] = $names;
    $again->close();

    $out[] = (new ZipArchive())->open($f, ZipArchive::CREATE | ZipArchive::EXCL) === ZipArchive::ER_EXISTS;
    $w = new ZipArchive();
    $out[] = $w->open($f, ZipArchive::OVERWRITE);
    $out[] = $w->numFiles;
    $w->addFromString('only.txt', 'x');
    $w->close();
    $x = new ZipArchive();
    $x->open($f);
    $out[] = $x->getNameIndex(0) . ' ' . $x->numFiles;
    $x->close();

    // what the e-tax page does: a temp file, OVERWRITE, then read back
    $tmp = tempnam($dir, 'etax');
    $t = new ZipArchive();
    $out[] = $t->open($tmp, ZipArchive::OVERWRITE);
    $t->addFromString('INV-1.xml', '<x/>');
    $t->addFromString('errors.txt', "a\r\nb\r\n");
    $t->close();
    $u = new ZipArchive();
    $u->open($tmp);
    $out[] = $u->getFromName('errors.txt') === "a\r\nb\r\n";
    $u->close();
    unlink($tmp);

    $e = new ZipArchive();
    $e->open("$dir/empty.zip", ZipArchive::CREATE);
    $out[] = $e->close();
    $out[] = file_exists("$dir/empty.zip");

    file_put_contents("$dir/not.zip", 'this is not a zip file at all');
    $out[] = (new ZipArchive())->open("$dir/not.zip") === ZipArchive::ER_NOZIP;
    return $out;
}

/** zlib: what PHP made read back, what phs makes read back by itself, bad data refused. */
function zlib(): array
{
    $s = 'ภาษาไผ่ hello hello hello hello';
    $big = str_repeat("แถว 1234567890 row\n", 400);
    $out = [];
    $out[] = gzuncompress(hex2bin('789c7bb063c1831d9b1eec58092277b63cd831e7c1ce0e858cd49c9c7c4c12008d1e1850')) === $s;
    $out[] = gzinflate(hex2bin('7bb063c1831d9b1eec58092277b63cd831e7c1ce0e858cd49c9c7c4c1200')) === $s;
    $out[] = gzdecode(hex2bin('1f8b080000000000000a7bb063c1831d9b1eec58092277b63cd831e7c1ce0e858cd49c9c7c4c120041052ee02d000000')) === $s;
    foreach ([-1, 0, 1, 9] as $lv) {
        $out[] = [gzuncompress(gzcompress($big, $lv)) === $big, gzinflate(gzdeflate($big, $lv)) === $big, gzdecode(gzencode($big, $lv)) === $big];
    }
    $out[] = strlen(gzcompress($big)) < strlen($big) / 10;
    $out[] = bin2hex(substr(gzcompress($s), 0, 2));
    $out[] = @gzinflate('not deflate at all');
    $out[] = @gzuncompress('xx');
    $out[] = @gzinflate(gzdeflate($big), 10) === false;
    return $out;
}

function main(): void
{
    echo json_encode(run('echo hello')), "\n";
    echo json_encode(run('echo to stderr 1>&2')), "\n";
    echo json_encode(run('exit 3')), "\n";
    echo json_encode(lines()), "\n";
    echo json_encode(is_resource('x')), json_encode(is_resource(null)), "\n";
    $dir = sys_get_temp_dir() . '/phs-procs-' . getmypid();
    @mkdir($dir);
    echo to_file($dir), "\n";
    // a PDF's bytes through (string) and strval, as Pdf.php reads the file the browser wrote
    file_put_contents("$dir/b.pdf", "%PDF-1.4\n%\xd3\xeb\xe9\xe1\n");
    $raw = (string) file_get_contents("$dir/b.pdf");
    echo bin2hex($raw), ' ', strlen($raw), ' ', bin2hex(strval("\xff\xfe")), ' ', bin2hex((string) "\xc3"), "\n";
    echo json_encode(zips($dir), JSON_UNESCAPED_UNICODE), "\n";
    echo json_encode(zlib()), "\n";
    echo json_encode([extension_loaded('zip'), extension_loaded('zlib'), extension_loaded('no_such_thing')]), "\n";
    // a string read byte by byte and joined again (an installer splitting its SQL): the same bytes
    $s = "COMMENT 'ไทย ๑๒'; x";
    $o = '';
    for ($i = 0; $i < strlen($s); $i++) {
        $o .= $s[$i];
    }
    echo $o === $s ? 'same' : 'differs', ' ', strlen($s[8]), ' ', bin2hex($s[8] . $s[-1]), "\n";
    // .= on a variable grows it in place: a long string built byte by byte, Thai, bytes, numbers
    $big = str_repeat("INSERT ('ก', 'x'); ", 20000);
    $buf = '';
    $n = strlen($big);
    for ($i = 0; $i < $n; $i++) {
        $buf .= $big[$i];
    }
    $copy = $buf;
    $buf .= "\xff";
    $z = null;
    $z .= 5;
    $z .= 1.5;
    echo $buf === $big . "\xff" ? 'same' : 'differs', ' ', strlen($copy), ' ', $copy === $big ? 'kept' : 'changed', ' ', $z, ' ', ($w = 'a') . ($w .= 'b'), "\n";
    // a picture's size and a file's kind from its bytes, as PHP's getimagesize and finfo
    $png = hex2bin('89504e470d0a1a0a0000000d494844520000012c000000c80806000000') . str_repeat("\0", 20);
    $gif = 'GIF89a' . hex2bin('4001c800f70000') . str_repeat("\0", 20);
    $jpg = hex2bin('ffd8ffe00010') . str_repeat("\0", 14) . hex2bin('ffc0001108' . '01e0' . '0280' . '03') . str_repeat("\0", 20);
    $webp = 'RIFF' . hex2bin('00000000') . 'WEBPVP8X' . hex2bin('0a000000000000003f0100c70000') . str_repeat("\0", 20);
    foreach (['png' => $png, 'gif' => $gif, 'jpg' => $jpg, 'webp' => $webp, 'text' => 'not a picture'] as $k => $b) {
        echo $k, ' ', json_encode(@getimagesizefromstring($b)), "\n";
    }
    $fi = new finfo(FILEINFO_MIME_TYPE);
    foreach (['png' => $png, 'jpg' => $jpg, 'gif' => $gif, 'webp' => $webp, 'pdf' => "%PDF-1.7\n%\xe2\xe3\xcf\xd3\n1 0 obj\n", 'text' => "hello\nworld\n", 'bin' => "\x00\x01\x02\x03\xff", 'html' => "<!DOCTYPE html>\n<html><body>x</body></html>\n"] as $k => $b) {
        echo $k, ' ', $fi->buffer($b), "\n";
    }
    echo pathinfo('/a/b/logo.PNG', PATHINFO_EXTENSION), ' ', pathinfo('/a/b/logo.PNG', PATHINFO_FILENAME), ' ', pathinfo('/a/b/logo.PNG', PATHINFO_BASENAME), ' ', pathinfo('/a/b/logo.PNG', PATHINFO_DIRNAME), "\n";
    // inflate_init / inflate_add: whole, cut short (what is there), junk after the end, not DEFLATE
    $z = gzcompress(str_repeat('ไผ่ bamboo ', 300));
    $c = inflate_init(ZLIB_ENCODING_DEFLATE);
    $whole = inflate_add($c, $z . 'junk', ZLIB_SYNC_FLUSH);
    $c2 = inflate_init(ZLIB_ENCODING_DEFLATE);
    $part = inflate_add($c2, substr($z, 0, intdiv(strlen($z), 2)), ZLIB_SYNC_FLUSH);
    $rest = inflate_add($c2, substr($z, intdiv(strlen($z), 2)), ZLIB_SYNC_FLUSH);
    $raw = inflate_init(ZLIB_ENCODING_RAW);
    $r = inflate_add($raw, gzdeflate('hello hello hello'), ZLIB_FINISH);
    $g = inflate_add(inflate_init(ZLIB_ENCODING_GZIP), gzencode('gz text'), ZLIB_FINISH);
    $bad = @inflate_add(inflate_init(ZLIB_ENCODING_DEFLATE), "\x00\x01\x02\x03", ZLIB_SYNC_FLUSH);
    echo strlen($whole), ' ', strlen($part) > 0 ? 'some' : 'none', ' ', $part . $rest === str_repeat('ไผ่ bamboo ', 300) ? 'joined' : 'differs', ' ', $r, ' ', $g, ' ', var_export($bad, true), ' ', get_class($c), "\n";
    echo finfo_buffer(finfo_open(FILEINFO_MIME), "สวัสดี\n"), ' ', image_type_to_mime_type(IMAGETYPE_WEBP), "\n";
    // preg on bytes that are not UTF-8 (a PDF): offsets in bytes, matches as bytes; /u refuses them
    $pdf = "%PDF-1.7\n%\xe2\xe3\xcf\xd3\n12 0 obj\n<< /Type /Catalog /A << /B 1 >> >>\nendobj\n";
    preg_match('/(?<![0-9])12 0 obj\s*<</', $pdf, $m, PREG_OFFSET_CAPTURE);
    echo json_encode($m), ' ', bin2hex(preg_replace('/obj/', 'OBJ', "\xff obj")), ' ', json_encode(preg_split('/ /', "\xe2 x")), ' ';
    echo var_export(preg_match('/x/u', "\xff x"), true), ' ', preg_last_error(), ' ', var_export(preg_replace('/x/u', 'y', "\xff x"), true), ' ', preg_last_error(), "\n";
    foreach (glob("$dir/*") as $f) {
        unlink($f);
    }
    rmdir($dir);
}

main();
