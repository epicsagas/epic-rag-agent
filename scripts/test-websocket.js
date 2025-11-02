#!/usr/bin/env node

/**
 * WebSocket Test Script for Phase 5.1
 * Tests real-time chat functionality via WebSocket
 *
 * Usage: node scripts/test-websocket.js [token] [conversation_id]
 */

const WebSocket = require('ws');

// Configuration
const GATEWAY_URL = process.env.GATEWAY_URL || 'http://localhost:8080';
const WS_URL = GATEWAY_URL.replace('http', 'ws') + '/ws/chat';

// ANSI colors
const colors = {
  reset: '\x1b[0m',
  red: '\x1b[31m',
  green: '\x1b[32m',
  yellow: '\x1b[33m',
  blue: '\x1b[34m',
  magenta: '\x1b[35m',
};

function log(message, color = 'reset') {
  console.log(`${colors[color]}${message}${colors.reset}`);
}

function logTest(message) {
  log(`\n🧪 TEST: ${message}`, 'yellow');
}

function logSuccess(message) {
  log(`✓ PASS: ${message}`, 'green');
}

function logFailure(message) {
  log(`✗ FAIL: ${message}`, 'red');
}

function logInfo(message) {
  log(`ℹ INFO: ${message}`, 'blue');
}

// Get JWT token
async function getToken() {
  const fetch = (await import('node-fetch')).default;

  logTest('Getting JWT token...');

  const response = await fetch(`${GATEWAY_URL}/auth/login`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ username: 'admin', password: 'admin' }),
  });

  const data = await response.json();

  if (data.token) {
    logSuccess('JWT token obtained');
    return data.token;
  } else {
    logFailure('Failed to obtain JWT token');
    throw new Error('No token in response');
  }
}

// Create conversation
async function createConversation(token) {
  const fetch = (await import('node-fetch')).default;

  logTest('Creating test conversation...');

  const response = await fetch(`${GATEWAY_URL}/api/v1/conversations`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      'Authorization': `Bearer ${token}`,
    },
    body: JSON.stringify({
      title: 'WebSocket Test Conversation',
      context: { test: true },
    }),
  });

  const data = await response.json();

  if (data.conversation_id) {
    logSuccess(`Conversation created: ${data.conversation_id}`);
    return data.conversation_id;
  } else {
    logFailure('Failed to create conversation');
    throw new Error('No conversation_id in response');
  }
}

// Test WebSocket connection
function testWebSocket(token, conversationId) {
  return new Promise((resolve, reject) => {
    logTest('Testing WebSocket connection...');

    const ws = new WebSocket(WS_URL, {
      headers: {
        'Authorization': `Bearer ${token}`,
      },
    });

    let testsPassed = 0;
    let testsFailed = 0;
    let receivedMessages = [];

    ws.on('open', () => {
      logSuccess('WebSocket connected');
      testsPassed++;

      // Test 1: Ping/Pong
      logTest('Sending ping...');
      ws.send(JSON.stringify({ type: 'ping' }));
    });

    ws.on('message', (data) => {
      try {
        const message = JSON.parse(data.toString());
        receivedMessages.push(message);

        logInfo(`Received: ${message.type}`);

        // Handle different message types
        switch (message.type) {
          case 'pong':
            logSuccess('Pong received');
            testsPassed++;

            // Test 2: Send query
            logTest('Sending query message...');
            ws.send(JSON.stringify({
              type: 'query',
              conversation_id: conversationId,
              message: 'What is retrieval augmented generation?',
              context: { max_results: 5 },
            }));
            break;

          case 'response_start':
            logSuccess('Response started');
            logInfo(`Message ID: ${message.message_id}`);
            testsPassed++;
            break;

          case 'content_delta':
            process.stdout.write(colors.blue + message.delta + colors.reset);
            testsPassed++;
            break;

          case 'response_end':
            console.log(); // New line after streaming
            logSuccess('Response completed');
            logInfo(`Sources: ${message.metadata.sources.length}`);
            logInfo(`Total tokens: ${message.metadata.total_tokens}`);
            logInfo(`Retrieval time: ${message.metadata.retrieval_time_ms}ms`);
            logInfo(`Generation time: ${message.metadata.generation_time_ms}ms`);
            testsPassed++;

            // Close connection after successful test
            ws.close();
            break;

          case 'error':
            logFailure(`Error: ${message.message}`);
            testsFailed++;
            ws.close();
            break;

          default:
            logInfo(`Unknown message type: ${message.type}`);
        }
      } catch (error) {
        logFailure(`Failed to parse message: ${error.message}`);
        testsFailed++;
      }
    });

    ws.on('error', (error) => {
      logFailure(`WebSocket error: ${error.message}`);
      testsFailed++;
      reject(error);
    });

    ws.on('close', () => {
      logInfo('WebSocket connection closed');

      // Summary
      log('\n========================================', 'blue');
      log('WEBSOCKET TEST SUMMARY', 'blue');
      log('========================================', 'blue');
      log(`Tests Passed: ${testsPassed}`, 'green');
      log(`Tests Failed: ${testsFailed}`, 'red');
      log(`Messages Received: ${receivedMessages.length}`, 'blue');

      if (testsFailed === 0 && testsPassed >= 3) {
        log('\n🎉 WebSocket tests PASSED!', 'green');
        resolve({ passed: testsPassed, failed: testsFailed });
      } else {
        log('\n⚠️  WebSocket tests FAILED!', 'red');
        reject(new Error(`${testsFailed} tests failed`));
      }
    });

    // Timeout after 30 seconds
    setTimeout(() => {
      if (ws.readyState === WebSocket.OPEN) {
        logFailure('Test timeout after 30 seconds');
        ws.close();
        reject(new Error('Test timeout'));
      }
    }, 30000);
  });
}

// Main test execution
async function main() {
  try {
    log('========================================', 'blue');
    log('PHASE 5.1 WEBSOCKET TEST SUITE', 'blue');
    log('========================================', 'blue');

    // Get arguments or create new conversation
    let token = process.argv[2];
    let conversationId = process.argv[3];

    if (!token) {
      token = await getToken();
    } else {
      logInfo('Using provided token');
    }

    if (!conversationId) {
      conversationId = await createConversation(token);
    } else {
      logInfo(`Using provided conversation ID: ${conversationId}`);
    }

    // Run WebSocket tests
    await testWebSocket(token, conversationId);

    process.exit(0);
  } catch (error) {
    logFailure(`Test suite failed: ${error.message}`);
    console.error(error);
    process.exit(1);
  }
}

// Check for required dependencies
try {
  require.resolve('ws');
} catch (e) {
  log('Installing required dependencies...', 'yellow');
  const { execSync } = require('child_process');
  execSync('npm install ws node-fetch@2', { stdio: 'inherit' });
}

main();
