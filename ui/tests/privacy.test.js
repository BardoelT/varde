// The guards of CSD-043 on the interface code: it asks nothing of the network, keeps nothing in the storage of the
// web component and logs nothing.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const UI = fileURLToPath(new URL('..', import.meta.url));

/** Every file of `ui/` outside its tests that is text, as [name, content]. */
function sources(directory = UI) {
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) return entry.name === 'tests' ? [] : sources(path);
    return /\.(js|html|css|svg)$/.test(entry.name) ? [[relative(UI, path), readFileSync(path, 'utf8')]] : [];
  });
}

/** The names of the files that hold a match of `pattern`, with the match. */
const matches = (pattern) => sources().flatMap(([name, text]) => (text.match(pattern) ?? []).map((found) => `${name}: ${found}`));

test('test_csd043_ac_1_2_the_interface_code_asks_nothing_of_the_network', () => {
  assert.ok(sources().length > 20, 'the files are found');
  assert.deepEqual(matches(/\bfetch\s*\(|\b(XMLHttpRequest|WebSocket|EventSource|sendBeacon|WebTransport|RTCPeerConnection)\b/g), []);
  // An XML namespace is a name, not an address that is asked for.
  assert.deepEqual(matches(/\b(https?|wss?|ftp):\/\/(?!www\.w3\.org\/)[^\s'"`)]*|(src|href)=["']\/\/[^"']*/g), []);
});

test('test_csd043_ac_4_1_the_interface_keeps_nothing_in_web_storage', () => {
  assert.deepEqual(matches(/\b(localStorage|sessionStorage|indexedDB)\b|document\.cookie/g), []);
});

test('test_csd043_ac_5_1_the_interface_logs_nothing', () => {
  assert.deepEqual(matches(/\bconsole\s*\./g), []);
});
