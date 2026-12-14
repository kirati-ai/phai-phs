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
    // a PKCS#12 that PHP 8.2's openssl wrote (phs/tests/data/test.p12): read, its certificate's fields, a SHA-512 signature
    $p12 = base64_decode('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');
    echo var_export(openssl_pkcs12_read($p12, $p12_none, 'wrong'), true), ' ', var_export(isset($p12_none), true), ' ', var_export(openssl_error_string() !== false, true), "\n";
    $ok = openssl_pkcs12_read($p12, $certs, 'p12-pass');
    $key = openssl_pkey_get_private($certs['pkey']);
    $info = openssl_x509_parse($certs['cert']);
    $signed = openssl_sign('<x>ไผ่</x>', $sig, $key, OPENSSL_ALGO_SHA512);
    echo var_export($ok, true), ' ', strlen($certs['cert']), ' ', strlen($certs['pkey']), ' ', $key instanceof OpenSSLAsymmetricKey ? 'key' : 'no', ' ', $info['subject']['O'], ' ', $info['issuer']['CN'], ' ', $info['serialNumber'], ' ', $info['validTo_time_t'] - $info['validFrom_time_t'], ' ';
    echo var_export($signed, true), ' ', substr(bin2hex($sig), 0, 32), ' ', openssl_verify('<x>ไผ่</x>', $sig, $certs['cert'], OPENSSL_ALGO_SHA512), ' ', openssl_verify('<x>ไม้</x>', $sig, $certs['cert'], OPENSSL_ALGO_SHA512), "\n";
    foreach (glob("$dir/*") as $f) {
        unlink($f);
    }
    rmdir($dir);
    dom_case();
    var_dump(null, true, false, 0, -7, 2.0, -0.0, 0.1, 1e25, 1.5e-7, 'ไผ่', "a\0b", [], [1, 'k' => ['x' => null, 2 => [3.25]]]);
}

// DOM as Xades and EtaxXml use it: namespaces kept as libxml keeps them, saveXML, C14N, loadXML, XPath
function dom_case()
{
    $DS = 'http://www.w3.org/2000/09/xmldsig#'; $X = 'http://uri.etsi.org/01903/v1.3.2#';
    $R = 'urn:etda:uncefact:data:standard:TaxInvoice_CrossIndustryInvoice:2'; $A = 'urn:etda:uncefact:data:standard:TaxInvoice_ReusableAggregateBusinessInformationEntity:2';
    $doc = new DOMDocument('1.0', 'UTF-8');
    $root = $doc->createElementNS($R, 'rsm:TaxInvoice_CrossIndustryInvoice');
    $root->setAttributeNS('http://www.w3.org/2000/xmlns/', 'xmlns:ram', $A);
    $doc->appendChild($root);
    $id = $doc->createElementNS($A, 'ram:ID');
    $id->appendChild($doc->createTextNode('ใบกำกับ <1> & "2" ' . "\r\t>"));
    $id->setAttribute('schemeAgencyID', 'ETDA & "co" <x>' . "\n\t");
    $id->setAttribute('a', '1');
    $root->appendChild($id);
    $root->appendChild($doc->createElementNS($A, 'ram:Empty'));
    $sig = $doc->createElementNS($DS, 'ds:Signature');
    $sig->setAttribute('Id', 'sig1');
    echo $root->C14N(), "\n";
    $root->appendChild($sig);
    $info = $doc->createElementNS($DS, 'ds:SignedInfo');
    $sig->appendChild($info);
    $qp = $doc->createElementNS($X, 'xades:QualifyingProperties');
    $obj = $doc->createElementNS($DS, 'ds:Object');
    $sig->appendChild($obj);
    $obj->appendChild($qp);
    $p = $doc->createElementNS($X, 'xades:SignedProperties');
    $qp->appendChild($p);
    $dm = $doc->createElementNS($DS, 'ds:DigestMethod');
    $p->appendChild($dm);
    $dm->setAttribute('Algorithm', 'x');
    $v = $doc->createElementNS($DS, 'ds:DigestValue');
    $info->appendChild($v);
    $v->textContent = 'abc<';
    echo $p->C14N(), "\n", $info->C14N(), "\n", $doc->saveXML();
    echo $doc->saveXML($id), "\n", $doc->C14N(), "\n";
    $d2 = new DOMDocument();
    echo var_export($d2->loadXML($doc->saveXML()), true), "\n";
    $x = new DOMXPath($d2);
    $x->registerNamespace('ds', $DS);
    $x->registerNamespace('xades', $X);
    $s = $x->query('/*/ds:Signature')->item(0);
    echo get_class($s), ' ', $s->getAttribute('Id'), ' ', $x->query('ds:SignedInfo/ds:DigestValue', $s)->item(0)->textContent, ' ', $x->query('ds:Object/xades:QualifyingProperties/xades:SignedProperties', $s)->length, ' ';
    echo var_export($x->query('ds:Nope', $s)->item(0), true), ' ', $x->query('ds:Object/xades:QualifyingProperties/xades:SignedProperties/ds:DigestMethod[@Algorithm="x"]', $s)->length, ' ', $x->query('ds:Object/xades:QualifyingProperties/xades:SignedProperties/ds:DigestMethod[@Algorithm="y"]', $s)->length, "\n";
    echo $x->query('ds:Object/xades:QualifyingProperties/xades:SignedProperties', $s)->item(0)->C14N(), "\n";
    $s->parentNode->removeChild($s);
    echo $d2->documentElement->C14N(), "\n";
    $d3 = new DOMDocument();
    echo var_export(@$d3->loadXML('<a x="1"><b>'), true), var_export(@$d3->loadXML('not xml'), true), "\n";
    $d3->loadXML("<?xml version=\"1.0\"?>\r\n<!-- c --><r xmlns=\"urn:d\" z=\"2\" b:y=\"3\" xmlns:b=\"urn:b\" a=\"l1\nl2\">t&amp;&#x0E44;<![CDATA[<raw>]]><e/><?pi x?></r>");
    echo $d3->C14N(), "|", $d3->saveXML(), "|", $d3->documentElement->textContent, "|", $d3->documentElement->firstChild->nodeValue, "\n";
    $d4 = new DOMDocument();
    $d4->appendChild($d4->createElement('t', 'ไผ่ &amp; &lt;'));
    // createElement keeps a prefixed name whole, with no namespace (as libxml): e-Tax's ram:ID
    $d5 = new DOMDocument('1.0', 'UTF-8');
    $r5 = $d5->appendChild($d5->createElementNS('urn:x', 'rsm:Doc'));
    $r5->appendChild($d5->createElement('ram:ID', '388'));
    echo $d5->saveXML(), $r5->C14N(), "\n";
    // a string written into by position (a UUID's version bits over random bytes)
    $s = "abcdef"; $s[1] = 'X'; $s[-1] = 'Z'; $s[8] = '!'; $s[0] = 'l';
    $b = "\x00\x11\x22\x33\x44\x55\x66\x77\x88\x99";
    $b[6] = chr(ord($b[6]) & 0x0f | 0x40); $b[8] = chr(ord($b[8]) & 0x3f | 0x80);
    echo $s, '|', bin2hex($b), "\n";
    try { $s[] = 'y'; } catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
    try { $s[2] = ''; } catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
    echo $d4->saveXML();
}


main();
