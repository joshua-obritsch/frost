/**
 * Main test runner.
 */

const { Parser } = require('../parser/Parser');
const assert = require('assert');

/**
 * List of tests.
 */
const tests = [
  require('./literals-test.js'),
  require('./statement-list-test.js'),
  require('./block-test.js'),
  require('./empty-statement-test.js'),
  require('./math-test.js'),
];

const parser = new Parser();

/**
 * For manual tests.
 */
function exec() {
  const program = `

    (2 + 2) * 2;

  `;

  const ast = parser.parse(program);

  console.log(JSON.stringify(ast, null, 2));
}

// Manual test:
exec();

/**
 * Test function.
 */
function test(program, expected) {
  const ast = parser.parse(program);

  assert.deepEqual(ast, expected);
}

// Run all tests:

tests.forEach(testRun => testRun(test));

console.log('All tests passed!');
