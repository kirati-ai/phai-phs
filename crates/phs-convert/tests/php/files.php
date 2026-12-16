<?php
// fopen and what works on what it opens (flock, ftruncate, rewind, fseek, ftell, fflush), getenv and
// strtr: what phai-studio.monrak.net's counts and board use. The output is PHP 8.2's (files.out).

function show($label, $v)
{
    echo $label, ': ', var_export($v, true), "\n";
}

function main()
{
    $f = sys_get_temp_dir() . '/phs-files-test-' . getmypid() . '.json';
    @unlink($f);

    // the counts of the site: c+ makes it, a lock, read, written again from the start
    $h = fopen($f, 'c+');
    show('open c+', is_resource($h));
    show('lock ex', flock($h, LOCK_EX));
    show('read empty', stream_get_contents($h));
    show('write', fwrite($h, '{"downloads":1}'));
    show('flush', fflush($h));
    show('tell', ftell($h));
    show('truncate', ftruncate($h, 0));
    show('tell after truncate', ftell($h));
    show('rewind', rewind($h));
    show('write again', fwrite($h, '{"downloads":2}'));
    show('unlock', flock($h, LOCK_UN));
    show('close', fclose($h));
    show('is still', is_resource($h));
    show('file', file_get_contents($f));

    // read it back: a shared lock, the whole of it
    $h = fopen($f, 'c+');
    show('lock sh', flock($h, LOCK_SH));
    show('read', stream_get_contents($h));
    show('eof', feof($h));
    fclose($h);

    // r+: read some, then write where the reading stands
    $h = fopen($f, 'r+');
    show('fread', fread($h, 3));
    show('write mid', fwrite($h, 'XY'));
    show('seek', fseek($h, 0));
    show('fgets', fgets($h));
    show('seek end', fseek($h, -3, SEEK_END));
    show('tail', fread($h, 10));
    show('seek before start', fseek($h, -1));
    fclose($h);

    // w truncates, a adds at the end, x will not open what is there, r will not make it
    $h = fopen($f, 'w');
    fwrite($h, "one\n");
    fclose($h);
    $h = fopen($f, 'a');
    fwrite($h, "two\n");
    show('read from a', @fread($h, 10));
    fclose($h);
    show('after a', file_get_contents($f));
    $h = fopen($f, 'a+');
    show('read from a+', fgets($h));
    fwrite($h, "three\n");
    fclose($h);
    show('after a+', file_get_contents($f));
    show('x on a file', @fopen($f, 'x'));
    show('r missing', @fopen($f . '.missing', 'r'));
    show('w+ then read', (function () use ($f) {
        $h = fopen($f, 'w+');
        fwrite($h, 'abc');
        rewind($h);
        $s = fread($h, 10);
        fclose($h);
        return $s;
    })());
    // a write to a file opened only to read, and a read of one opened only to write
    $h = fopen($f, 'r');
    show('write to r', @fwrite($h, 'z'));
    fclose($h);
    $h = fopen($f, 'w');
    show('read from w', @fread($h, 3));
    show('lock nb', flock($h, LOCK_EX | LOCK_NB));
    fclose($h);
    unlink($f);

    // getenv
    show('getenv missing', getenv('PHS_SURELY_NOT_SET_9Q7'));
    show('getenv path', is_string(getenv('PATH')));
    show('getenv all', is_array(getenv()));

    // strtr: the board's Thai digits, the longest key first, nothing replaced twice
    $digits = ['๐' => '0', '๑' => '1', '๒' => '2', '๓' => '3', '๔' => '4', '๕' => '5', '๖' => '6', '๗' => '7', '๘' => '8', '๙' => '9'];
    show('thai digits', strtr(' ๑๒ ', $digits));
    show('longest', strtr('Hi all, I said hello', ['Hi' => 'Hello', 'hello' => 'hi', 'H' => 'X']));
    show('not twice', strtr('ab', ['a' => 'b', 'b' => 'a']));
    show('empty key', @strtr('abc', ['' => 'x', 'b' => 'B']));
    show('empty pairs', strtr('abc', []));
    show('int keys', strtr('a1b2', [1 => 'one', 2 => 'two']));
    show('bytes', strtr('hello', 'el', 'ip'));
    show('bytes uneven', strtr('hello', 'elo', 'ip'));
    show('bytes empty', strtr('hello', '', 'x'));
}

main();
