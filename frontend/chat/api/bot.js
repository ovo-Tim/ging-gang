import { appState } from '/chat/state/appState.js';
import { Message } from '/chat/models/Message.js';
import { Contact } from '/chat/models/Contact.js';
import { getHttpBaseUrl } from '/chat/api/config.js';

// Special LLM chatbot contact (shown like a friend)
export const BOT_CONTACT_ID = -42;
const BOT_COOKIE_KEY = 'profile-bot-history';
const BOT_MAX_HISTORY = 24;
export const BOT_CONTACT = {
    id: BOT_CONTACT_ID,
    name: 'Profile Buddy',
    description: 'Guides you to capture your vibe.',
    pfp_url: '/data/10.png'
};

function setCookie(name, value, days = 7) {
    const expires = new Date(Date.now() + days * 864e5).toUTCString();
    document.cookie = `${name}=${encodeURIComponent(value)}; expires=${expires}; path=/`;
}

function getCookie(name) {
    return document.cookie.split('; ').reduce((acc, cur) => {
        const [k, ...rest] = cur.split('=');
        if (k === name) acc = decodeURIComponent(rest.join('='));
        return acc;
    }, '');
}

function loadBotHistory() {
    try {
        const raw = getCookie(BOT_COOKIE_KEY);
        if (!raw) return [];
        const parsed = JSON.parse(raw);
        return Array.isArray(parsed) ? parsed : [];
    } catch (err) {
        console.warn('Failed to read bot cookie', err);
        return [];
    }
}

/**
 * @param {Array<{role: string, content: string}>} messages
 */
function saveBotHistory(messages) {
    try {
        setCookie(BOT_COOKIE_KEY, JSON.stringify(messages || []));
    } catch (err) {
        console.warn('Failed to write bot cookie', err);
    }
}

const botState = {
    /** @type {Array<{role: string, content: string}>} */
    history: [],
    /** @type {boolean} true when waiting for user input (do not poll) */
    waitingForUser: false,
    /** @type {boolean} true once we have pulled initial server history */
    initialized: false,
    /** @type {boolean} true if cookie history was found (don't send backend request) */
    hasCookieHistory: false,
    /** @type {Promise<void> | null} */
    inflight: null,
    /** @type {number | null} polling interval ID */
    pollIntervalId: null,
};

// Load cookie history if it exists - this will be used instead of fetching from backend
const cookieHistory = loadBotHistory();
if (cookieHistory.length > 0) {
    botState.history = cookieHistory;
    botState.hasCookieHistory = true;
    botState.initialized = true; // Mark as initialized so we don't fetch from backend
    botState.waitingForUser = true; // Assume we're waiting for user input if history exists
} else {
    botState.hasCookieHistory = false;
    botState.waitingForUser = false;
    botState.initialized = false;
}

async function postUserDescription(messages) {
    const response = await fetch(`${getHttpBaseUrl()}/user/description`, {
        method: 'POST',
        headers: {
            'Content-Type': 'application/json',
        },
        body: JSON.stringify({ messages }),
        credentials: 'include',
    });
    if (!response.ok) {
        throw new Error(`user/description failed: ${response.status}`);
    }
    let res = await response.json();
    console.log(res);
    return res;
}

/**
 * Convert OpenAI-style history into UI messages.
 * @param {Array<{role: string, content: string}>} openAiMessages
 * @param {number} selfId
 * @returns {Array<Message>}
 */
export function openAiHistoryToMessages(openAiMessages, selfId) {
    const arr = [];
    for (const m of openAiMessages || []) {
        const role = (m?.role || '').toLowerCase();
        const isUser = role === 'user';
        arr.push(new Message({
            date: Date.now(),
            data: m?.content || '',
            user_id: isUser ? selfId : BOT_CONTACT_ID,
        }));
    }
    return arr;
}

/**
 * Backend returns { state: "Outputing"|"Finished", output: string, finished: boolean }.
 * We merge the backend's `output` with our local history (which includes user messages).
 * @param {any} payload
 * @param {string} reason
 */
function applyBotPayload(payload, reason = 'unknown') {
    if (!payload) return;

    // Backend response format: { state: "Outputing"|"Finished", output: string, finished: boolean }
    const backendOutput = typeof payload?.output === 'string' ? payload.output : '';
    const isFinished = payload?.finished === true;
    appState.setLLMGenerating(!isFinished);

    // If backend provides a messages array (future compatibility), use it
    if (Array.isArray(payload?.messages)) {
        botState.history = payload.messages.slice();
    } else if (backendOutput || botState.history.length > 0) {
        // Merge backend output with existing history
        // The last message should be the assistant's response (if it exists and is from assistant)
        const lastMsg = botState.history[botState.history.length - 1];
        const lastIsAssistant = lastMsg && lastMsg.role === 'assistant';

        if (lastIsAssistant) {
            // Update the last assistant message with the new output
            botState.history[botState.history.length - 1] = {
                role: 'assistant',
                content: backendOutput
            };
        } else if (backendOutput) {
            // Add a new assistant message
            botState.history.push({
                role: 'assistant',
                content: backendOutput
            });
        }
    }

    // Trim history
    while (botState.history.length > BOT_MAX_HISTORY) {
        botState.history.shift();
    }

    // Persist history and update flags.
    // `waitingForUser` means "backend is done, waiting for next user input".
    // While streaming (isFinished === false) we want polling to continue.
    saveBotHistory(botState.history);
    botState.waitingForUser = isFinished;
    botState.initialized = botState.history.length > 0 || botState.initialized;

    console.info('[bot] apply payload', {
        reason,
        historyLen: botState.history.length,
        waitingForUser: botState.waitingForUser,
        initialized: botState.initialized,
        outputLen: backendOutput.length,
        isFinished,
    });
    
    // Notify UI that there is an update.
    window.dispatchEvent(new Event('bot-message-update'));
}

export async function ensureBotInitialHistory() {
    if (botState.initialized) return;
    if (botState.inflight) return botState.inflight;

    console.info('[bot] ensure initial history');
    botState.inflight = (async () => {
        try {
            const payload = await postUserDescription([]);
            applyBotPayload(payload, 'initial');

            // Start polling if not finished yet
            if (!botState.waitingForUser) {
                startBotPolling();
            }
        } catch (err) {
            console.warn('Initial bot history fetch failed', err);
            botState.initialized = false;
        } finally {
            botState.inflight = null;
        }
    })();
    return botState.inflight;
}

async function pollBotProgress() {
    if (botState.waitingForUser) {
        stopBotPolling();
        return;
    }
    console.info('[bot] poll');
    try {
        // Send current history so backend knows where we are in the conversation
        const payload = await postUserDescription(botState.history);
        applyBotPayload(payload, 'poll');

        // If finished after this poll, stop polling
        if (botState.waitingForUser) {
            stopBotPolling();
        }
    } catch (err) {
        console.warn('Bot polling failed', err);
    }
}

export function startBotPolling() {
    if (botState.pollIntervalId !== null) {
        return; // Already polling
    }
    console.info('[bot] start polling');
    // Poll every 500ms for smooth streaming experience
    botState.pollIntervalId = setInterval(() => {
        pollBotProgress();
    }, 500);
}

function stopBotPolling() {
    if (botState.pollIntervalId !== null) {
        console.info('[bot] stop polling');
        clearInterval(botState.pollIntervalId);
        botState.pollIntervalId = null;
    }
}

export async function sendToBot(content) {
    // If we have cookie history, we're continuing the conversation
    // Mark that we're no longer just using cookie history - we're actively chatting
    if (botState.hasCookieHistory) {
        botState.hasCookieHistory = false; // Clear flag since we're now actively chatting
        botState.initialized = true; // Ensure we're marked as initialized
    }
    
    if (!botState.initialized) {
        await ensureBotInitialHistory();
    }
    
    // Add user message to history
    botState.history.push({ role: 'user', content });
    saveBotHistory(botState.history);

    botState.waitingForUser = false;

    console.info('[bot] sendToBot start', {
        historyLen: botState.history.length,
        waitingForUser: botState.waitingForUser
    });

    let assistantMessage = 'Generating...';
    try {
        const payload = await postUserDescription(botState.history);
        applyBotPayload(payload, 'user-send');

        // Start polling to get streaming updates
        if (!botState.waitingForUser) {
            startBotPolling();
        }
    } catch (err) {
        console.warn('Profile bot request failed', err);
    }

    return assistantMessage;
}

/**
 * Clear bot chat history and start a new conversation
 * This clears the cookie, resets state, and sends a request to backend
 */
export async function clearBotHistory() {
    // Clear cookie
    setCookie(BOT_COOKIE_KEY, '', -1); // Expire immediately
    
    // Reset state
    botState.history = [];
    botState.hasCookieHistory = false;
    botState.initialized = false;
    botState.waitingForUser = false;
    stopBotPolling();
    
    // Start a new conversation with backend
    try {
        await ensureBotInitialHistory();
    } catch (err) {
        console.warn('Failed to start new bot conversation', err);
        throw err;
    }
}

export function getBotHistory() {
    return botState.history;
}

export function getBotState() {
    return {
        waitingForUser: botState.waitingForUser,
        initialized: botState.initialized,
        hasCookieHistory: botState.hasCookieHistory
    };
}

export function getBotContact() {
    return new Contact(BOT_CONTACT);
}
