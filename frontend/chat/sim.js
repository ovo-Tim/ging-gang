const DEBUGGING = false;
const DEBUGGING2 = false;

// Get server config from global variable (set by config.js)
const SERVER_CONFIG = window.SERVER_CONFIG;

const /** @type {Map<number, HTMLImageElement>} */ profilePictures = new Map();
const /** @type {Map<number, 'loading' | 'ready' | 'broken'>} */ profilePictureStatus = new Map();

// Special LLM chatbot contact (shown like a friend)
const BOT_CONTACT_ID = -42;
const BOT_COOKIE_KEY = 'profile-bot-history';
const BOT_MAX_HISTORY = 24;
const BOT_CONTACT = {
    id: BOT_CONTACT_ID,
    name: 'Profile Buddy',
    description: 'Guides you to capture your vibe.',
    pfp_url: '../data/10.png'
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

export class Message {
    /**
     * @param {{
     *  date: number,
     *  data: string,
     *  user_id: number,
     * }} options
     */
    constructor(options) {
        this.date = options.date || ``;
        this.data = options.data || ``;
        this.user_id = options.user_id || 0;
    }
}

const mockContacts = [
    {
        id: 0,
        name: "myself",
        description: "why I need description",
        pfp_url: random_pfp()
    },
    {
        id: 1,
        name: "John Doe",
        description: "Product designer connecting dots between UX and AI.",
        pfp_url: random_pfp()
    },
    {
        id: 2,
        name: "Jane Doe",
        description: "Full-stack engineer who loves fast prototypes.",
        pfp_url: random_pfp()
    },
    {
        id: 3,
        name: "Jim Doe",
        description: "Community manager keeping conversations vibrant.",
        pfp_url: random_pfp()
    },
    {
        id: 4,
        name: "not gujiga",
        description: "Nonsense I know.",
        pfp_url: random_pfp()
    }
];

export let selfId = 0;

const generateRandomString = (/** @type {number} */ length) => String.fromCharCode(...new Array(length).fill().map(() => 97 + Math.trunc(Math.random() * 26)));
for (let i = 0; i < 20; ++i) {
    mockContacts.push({
        id: 5 + i,
        name: Math.random() > 0.5 ? generateRandomString(10) : (Math.random() > 0.2 ? `not gujiga` : `not mujica`),
        distance: Math.exp(Math.random() * 2) - 0.5,
        description: generateRandomString(20),
        pfp_url: random_pfp()
    });
}

class SimEnviron {
    constructor() {
        this.friends = [mockContacts[1], mockContacts[2]];
        this.pending = [mockContacts[3], mockContacts[4]];
        // Track pending contact IDs (in-memory storage for debugging mode)
        /** @type {Set<number>} */ this.pendingContactIds = new Set();
        /** @type {Map<number, Array<Message>>} */ this.chats = new Map();
    }
    searchContacts() {
        const data = [];
        for (let i = 0; i < 20; ++i)
            data.push(mockContacts[i + 5]);
        return data;
    }
    addToPending(contactId) {
        console.log(`add to pending ${contactId}`);
        this.pending.push(mockContacts[contactId]);
        return { success: true };
    }
    /**
     * @param {number} other
     * @param {string} data
     */
    send_message(other, data) {
        if (!this.chats.has(other))
            this.chats.set(other, []);
        this.chats.get(other).push(new Message({ date: Date.now(), data: data, user_id: selfId }));
        return true;
    }
    /**
     * @param {number} other
     * @param {string} data
     */
    receive_message(other, data) {
        if (!this.chats.has(other))
            this.chats.set(other, []);
        this.chats.get(other).push(new Message({ date: Date.now(), data: data, user_id: other }));
    }
    /**
     * @param {number} other
     * @returns {Array<Message>}
     */
    get_messages(other) {
        if (this.chats.has(other))
            return this.chats.get(other);
        return [];
    }
}

const simulatedEnvironment = new SimEnviron();
function refreshPendingContacts() {
    simulatedEnvironment.pendingContactIds.clear();
    for (let f of simulatedEnvironment.pending)
        simulatedEnvironment.pendingContactIds.add(f.id);
}

function random_pfp() {
    if (Math.random() < 0.3)
        return null;
    // if(Math.random() < 0.4)
    //     return `../data/${Math.trunc(Math.random() * 6)}.jpeg`;
    return `../data/${Math.trunc(6 + Math.random() * 5)}.png`;
}

// --- WebSocket-based message fetching (non-debug mode) ---
/** @type {WebSocket | null} */
let wsClient = null;
/** @type {Promise<WebSocket> | null} */
let wsReadyPromise = null;
/** @type {Map<number, Array<Message>>} */
const wsMessagesByContact = new Map();
/** @type {Set<number>} */
const wsLoadedContactIds = new Set();
/** @type {Map<string, { resolve: (v: any) => void, reject: (e: any) => void, timeoutId: number }>} */
const wsPendingRequests = new Map();

function makeRequestId() {
    return `${Date.now()}-${Math.random().toString(16).slice(2)}`;
}

/**
 * @param {number} contactId
 * @param {Array<{role: string, content: string}>} openAiMessages
 */
function storeOpenAiMessagesAsChat(contactId, openAiMessages) {
    const arr = [];
    for (const m of openAiMessages || []) {
        // Map OpenAI roles into our chat model.
        // - "user" is always self
        // - "assistant" (and anything else) is treated as the contact
        const isUser = (m?.role || '').toLowerCase() === 'user';
        arr.push(new Message({
            date: Date.now(),
            data: m?.content || '',
            user_id: isUser ? selfId : contactId,
        }));
    }
    wsMessagesByContact.set(contactId, arr);
    wsLoadedContactIds.add(contactId);
}

/**
 * Best-effort extraction of a messages array in OpenAI format.
 * @param {any} parsed
 * @returns {{contactId: number | null, requestId: string | null, messages: Array<{role: string, content: string}> | null}}
 */
function extractOpenAiMessagesEnvelope(parsed) {
    if (!parsed) return { contactId: null, requestId: null, messages: null };

    // Common wrappers we might see from Rust/serde enums:
    // - { Messages: { contact_id, request_id, messages: [...] } }
    // - { GetMessagesResult: { ... } }
    // - { type: "messages", contact_id, request_id, messages: [...] }
    // - { contact_id, messages: [...] }
    const envelope =
        parsed?.Messages ??
        parsed?.GetMessagesResult ??
        parsed?.GetChatResult ??
        parsed?.payload ??
        parsed?.data ??
        parsed;

    const messages = envelope?.messages;
    const isOpenAiMessagesArray =
        Array.isArray(messages) &&
        (messages.length === 0 ||
            (typeof messages[0] === 'object' &&
                typeof messages[0]?.role === 'string' &&
                typeof messages[0]?.content === 'string'));

    if (!isOpenAiMessagesArray) {
        return { contactId: null, requestId: null, messages: null };
    }

    const contactId =
        typeof envelope?.contact_id === 'number' ? envelope.contact_id :
            typeof envelope?.contactId === 'number' ? envelope.contactId :
                typeof parsed?.contact_id === 'number' ? parsed.contact_id :
                    typeof parsed?.contactId === 'number' ? parsed.contactId :
                        null;

    const requestId =
        typeof envelope?.request_id === 'string' ? envelope.request_id :
            typeof envelope?.requestId === 'string' ? envelope.requestId :
                typeof parsed?.request_id === 'string' ? parsed.request_id :
                    typeof parsed?.requestId === 'string' ? parsed.requestId :
                        null;

    return { contactId, requestId, messages };
}

function getWsUrl() {
    // Prefer explicit host/port to ensure cookies flow with same origin
    const host = SERVER_CONFIG?.host;
    const port = SERVER_CONFIG?.port;
    if (!host) throw new Error('SERVER_CONFIG.host is not defined');
    return `ws://${host}${port ? `:${port}` : ''}/msg_handle_ws`;
}

function getHttpBaseUrl() {
    // Prefer explicit host/port to ensure cookies flow with same origin.
    const host = SERVER_CONFIG?.host;
    const port = SERVER_CONFIG?.port;
    if (host) return `http://${host}${port ? `:${port}` : ''}`;
    if (SERVER_CONFIG?.baseUrl) return String(SERVER_CONFIG.baseUrl).replace(/\/+$/, '');
    throw new Error('SERVER_CONFIG.host (or SERVER_CONFIG.baseUrl) is not defined');
}

/**
 * If not debugging, set `selfId` from `GET [host]/me` which returns `{ user: number }`.
 * @returns {Promise<number>}
 */
export async function initSelfId() {
    if (DEBUGGING) return selfId;

    try {
        const response = await fetch(`${getHttpBaseUrl()}/me`, {
            method: 'GET',
            credentials: 'include',
            cache: 'no-store',
        });
        if (!response.ok) {
            if (response.status === 401) {
                throw new Error('401: Not authenticated');
            }
            throw new Error(`GET /me failed: ${response.status}`);
        }
        const data = await response.json();
        const next = data?.user?.id;
        if (typeof next !== 'number') {
            throw new Error(`GET /me returned invalid payload; expected { user: { id: number } }`);
        }
        selfId = next;
        return selfId;
    } catch (error) {
        if (error.message && error.message.includes('401')) {
            throw error;
        }
        // Network error or fetch failed
        throw new Error('Failed to connect to server. Please check your connection.');
    }
}

function ensureWebSocket() {
    if (wsReadyPromise) return wsReadyPromise;
    wsReadyPromise = new Promise((resolve, reject) => {
        try {
            wsClient = new WebSocket(getWsUrl());
        } catch (err) {
            wsReadyPromise = null;
            return reject(new Error('Failed to create WebSocket connection. Please check your connection.'));
        }

        wsClient.onopen = () => resolve(wsClient);
        wsClient.onerror = (event) => {
            console.error('WebSocket error', event);
            wsReadyPromise = null;
            reject(new Error('Failed to connect to server via WebSocket. Please check your connection.'));
        };
        wsClient.onclose = () => {
            wsReadyPromise = null;
        };
        wsClient.onmessage = (event) => {
            try {
                const parsed = typeof event.data === 'string' ? JSON.parse(event.data) : event.data;

                // New format support: OpenAI-style `messages` array.
                const extracted = extractOpenAiMessagesEnvelope(parsed);
                if (extracted.messages) {
                    // If this was a request/response, resolve it.
                    if (extracted.requestId && wsPendingRequests.has(extracted.requestId)) {
                        const pending = wsPendingRequests.get(extracted.requestId);
                        clearTimeout(pending.timeoutId);
                        wsPendingRequests.delete(extracted.requestId);
                        pending.resolve(extracted);
                    }

                    // Store in cache if we know which contact this is for.
                    if (typeof extracted.contactId === 'number') {
                        storeOpenAiMessagesAsChat(extracted.contactId, extracted.messages);
                    }
                    return;
                }

                // Backward-compatible: single incoming message event.
                const payload = parsed?.NewMessage || parsed?.payload || parsed?.data || parsed;
                if (!payload || !payload.sender_id || !payload.receiver_id) return;
                // Determine peer (the other participant)
                const peerId = payload.sender_id === selfId ? payload.receiver_id : payload.sender_id;
                const msg = new Message({
                    date: payload.created_at ? Date.parse(payload.created_at) : Date.now(),
                    data: payload.content || '',
                    user_id: payload.sender_id,
                });
                // Preserve additional fields when present
                msg.message_type = payload.message_type;
                msg.message_id = payload.message_id;
                msg.receiver_id = payload.receiver_id;
                if (!wsMessagesByContact.has(peerId)) wsMessagesByContact.set(peerId, []);
                const arr = wsMessagesByContact.get(peerId);
                arr.push(msg);
                arr.sort((a, b) => (a.date || 0) - (b.date || 0));
            } catch (err) {
                console.error('Failed to handle WS message', err);
            }
        };
    });
    return wsReadyPromise;
}

/**
 * Send a WS request and optionally await a response.
 * This is implemented defensively since the Rust backend isn't in this repo.
 * @param {any} obj
 * @param {number} timeoutMs
 * @returns {Promise<any>}
 */
async function wsSendRequest(obj, timeoutMs = 5000) {
    const ws = await ensureWebSocket();
    if (ws.readyState !== WebSocket.OPEN) {
        throw new Error('WebSocket is not open');
    }

    const requestId = obj?.request_id || obj?.requestId || makeRequestId();
    // Ensure the request has an id so we can resolve it if the server echoes it back.
    if (!obj.request_id && !obj.requestId) obj.request_id = requestId;

    const p = new Promise((resolve, reject) => {
        const timeoutId = setTimeout(() => {
            wsPendingRequests.delete(requestId);
            reject(new Error(`WS request timed out: ${requestId}`));
        }, timeoutMs);
        wsPendingRequests.set(requestId, { resolve, reject, timeoutId: /** @type {any} */ (timeoutId) });
    });

    ws.send(JSON.stringify(obj));
    return p;
}

async function fetchApi(path) {
    try {
        const response = await fetch(`${SERVER_CONFIG.baseUrl}/${path}`, {
            credentials: 'include',
            cache: 'no-store'
        });
        if (!response.ok) {
            if (response.status === 401) {
                throw new Error('401: Session expired');
            }
            throw new Error(`Request failed: ${response.status}`);
        }
        return response.json();
    } catch (error) {
        if (error.message && (error.message.includes('401') || error.message === 'Session expired')) {
            throw error;
        }
        console.error('Request error:', error);
        // Network error or fetch failed
        throw new Error('Failed to connect to server. Please check your connection.');
    }
}

function getBotContact() {
    return new Contact(BOT_CONTACT);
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
 * @returns {Array<Message>}
 */
function openAiHistoryToMessages(openAiMessages) {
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
}

async function ensureBotInitialHistory() {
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

function startBotPolling() {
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

async function sendToBot(content) {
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

export class Contact {
    /**
     * @param {{
     * id: number,
     * name: string,
     * distance?: number,
     * description?: string,
     * pfp_url?: string | null
     * }} options
     */
    constructor(options) {
        this.id = options.id;
        this.name = options.name || options.nickname;
        // Use typeof check to allow 0.0 as a valid distance value
        this.distance = (typeof options.distance === 'number') ? options.distance : Infinity;
        this.description = options.description || '';
        // Use default pfp if pfp_url is null or missing
        if (options.pfp_url === null || options.pfp_url === undefined || options.pfp_url === '') {
            // Get base URL from SERVER_CONFIG if available, otherwise construct it
            let baseUrl = 'http://127.0.0.1:3000'; // default fallback
            if (typeof SERVER_CONFIG !== 'undefined' && SERVER_CONFIG?.baseUrl) {
                baseUrl = SERVER_CONFIG.baseUrl;
            } else if (typeof getHttpBaseUrl === 'function') {
                try {
                    baseUrl = getHttpBaseUrl();
                } catch (e) {
                    // Use default fallback
                }
            }
            this.pfp_url = `${baseUrl}/pfp/default`;
        } else {
            this.pfp_url = options.pfp_url;
        }
        if (!profilePictures.has(this.id)) {
            let img = new Image();
            img.src = this.pfp_url;
            profilePictures.set(this.id, img);
            profilePictureStatus.set(this.id, 'loading');
            img.onload = () => {
                profilePictureStatus.set(this.id, 'ready');
            };
            img.onerror = () => {
                profilePictureStatus.set(this.id, 'broken');
            };
        }
    }
    /**
     * @param {number} hashMultiplier
     */
    get_random_generated_position(hashMultiplier) {
        let r = 0;
        for (let i = 0; i < this.name.length; ++i)
            r = (r * hashMultiplier + this.name.charCodeAt(i) * 0.6) % (Math.PI * 2);
        for (let i = 0; i < this.description.length; ++i)
            r = (r * hashMultiplier + this.description.charCodeAt(i) * 0.6) % (Math.PI * 2);
        return [this.distance * Math.sin(r), this.distance * Math.cos(r)];
    }
}

/**
 * @returns {Promise<{friends: Contact[], pending: Contact[]}>}
 */
export async function getContacts() {
    let friends = [], pending = [];
    if (!DEBUGGING) {
        let res = await fetchApi(`friends`);
        friends = res.friends || [];
        pending = res.pending || [];
        console.log(res);
        friends = friends.map((v) => {
            return new Contact(v);
        });
        pending = pending.map((v) => {
            return new Contact(v);
        });
    } else {
        friends = simulatedEnvironment.friends;
        pending = simulatedEnvironment.pending;
    }
    // Inject the chatbot so it appears as a friend
    const bot = getBotContact();
    friends = [bot, ...friends.filter((c) => c.id !== BOT_CONTACT_ID)];
    refreshPendingContacts();
    return {
        friends,
        pending
    };
}

/**
 * @param {{
 *   main_weight?: number,
 *   personality_weight?: number,
 *   hobbies_weight?: number,
 *   profession_weight?: number,
 *   limit?: number
 * }} params
 */
export async function searchNewContacts(params = {}) {
    if (DEBUGGING2) {
        const data = simulatedEnvironment.searchContacts();
        return data.map(contact => new Contact(contact));
    } else {
        // Build query string with parameters
        const queryParams = new URLSearchParams();
        // Use provided weights or defaults
        queryParams.set('main_weight', String(params.main_weight ?? 1.0));
        queryParams.set('personality_weight', String(params.personality_weight ?? 0.5));
        queryParams.set('hobbies_weight', String(params.hobbies_weight ?? 0.5));
        queryParams.set('profession_weight', String(params.profession_weight ?? 0.5));
        if (params.limit !== undefined) {
            queryParams.set('limit', String(params.limit));
        }
        
        const queryString = queryParams.toString();
        const url = `friends/similar?${queryString}`;
        const result = await fetchApi(url);
        console.log('[searchNewContacts] Raw response from /friends/similar:', result);
        const data = Array.isArray(result?.results) ? result.results : [];
        console.log('[searchNewContacts] Parsed results array:', data);
        const contacts = data.map(item => {
            const contactData = item.user || item;
            // Include distance from item.distance if it exists, since item.user doesn't contain it
            const contactWithDistance = {
                ...contactData,
                distance: typeof item.distance === 'number' ? item.distance : contactData.distance
            };
            console.log('[searchNewContacts] Processing item:', { item, contactData, distance: contactWithDistance.distance });
            return new Contact(contactWithDistance);
        });
        console.log('[searchNewContacts] Final contacts:', contacts.map(c => ({ id: c.id, name: c.name, distance: c.distance })));
        return contacts;
    }
}

/**
 * @param {number} contactId
 * @returns {Promise<{success: boolean}>}
 */
export async function addToPending(contactId) {
    if (DEBUGGING) {
        return simulatedEnvironment.addToPending(contactId);
    } else {
        // Note: The backend doesn't have an addToPending endpoint yet
        // This is a placeholder that should be implemented on the backend
        console.warn('addToPending endpoint not implemented on backend');
        throw new Error('Feature not yet implemented on backend');
    }
}

/**
 * @param {number} contactId
 * @returns {Promise<Array<Message>>}
*/
export async function getMessages(contactId) {
    if (contactId === BOT_CONTACT_ID) {
        // If cookie history exists, don't send backend request - just return the cookie history
        if (botState.hasCookieHistory) {
            console.info('[bot] getMessages - cookie history exists, not sending backend request', {
                historyLen: botState.history.length
            });
            return openAiHistoryToMessages(botState.history);
        }
        // No cookie history - fetch from backend
        if (!botState.initialized) {
            await ensureBotInitialHistory();
        }
        if (!botState.waitingForUser) {
            // Start polling if not already polling
            if (botState.pollIntervalId === null) {
                startBotPolling();
            }
        }
        console.info('[bot] getMessages', {
            historyLen: botState.history.length,
            waitingForUser: botState.waitingForUser,
            initialized: botState.initialized
        });
        // When waitingForUser, do not hit the server; just return cached history.
        return openAiHistoryToMessages(botState.history);
    }
    if (DEBUGGING) {
        return simulatedEnvironment.get_messages(contactId);
    } else {
        // Always fetch the latest chat history over HTTP.
        // The previous implementation only fetched once and then returned a cached in-memory array,
        // which makes newly sent messages invisible until a full page refresh.
        //
        // We still establish WS (if your backend uses it for other realtime events), but history is HTTP.
        try {
            await ensureWebSocket();
        } catch (err) {
            console.warn('WebSocket connection failed, continuing with HTTP only', err);
        }

        try {
            const url = new URL(`${SERVER_CONFIG.baseUrl}/chat/history`);
            url.searchParams.set('target_user_id', String(contactId));
            // Cache-bust to avoid browser/proxy returning a cached response.
            url.searchParams.set('_ts', String(Date.now()));

            const response = await fetch(url.toString(), {
                method: 'GET',
                credentials: 'include',
                cache: 'no-store',
            });
            if (!response.ok) {
                if (response.status === 401) {
                    throw new Error('401: Session expired');
                }
                throw new Error(`Request failed: ${response.status}`);
            }
            const result = await response.json();

            const messageArray = Array.isArray(result?.messages) ? result.messages : [];
            const arr = [];
            for (const m of messageArray) {
                if (!m) continue;
                arr.push(new Message({
                    date: typeof m?.date === 'number'
                        ? m.date
                        : (m?.created_at ? Date.parse(m.created_at) : Date.now()),
                    data: m?.data ?? m?.content ?? '',
                    user_id: typeof m?.user_id === 'number'
                        ? m.user_id
                        : (typeof m?.sender_id === 'number' ? m.sender_id : contactId),
                }));
            }
            arr.sort((a, b) => (a.date || 0) - (b.date || 0));
            console.log(arr);
            // Keep a cache for anything else in the app that uses it, but don't use it to suppress HTTP.
            wsMessagesByContact.set(contactId, arr);
            wsLoadedContactIds.add(contactId);
            return [...arr];
        } catch (err) {
            if (err.message && err.message.includes('401')) {
                throw err;
            }
            // If HTTP fails, fall back to whatever we have in memory (if any).
            console.warn('HTTP get_messages request failed; falling back to cached messages', err);
            if (!wsMessagesByContact.has(contactId)) {
                throw new Error('Failed to connect to server. Please check your connection.');
            }
            return [...wsMessagesByContact.get(contactId)];
        }
    }
}

/**
 *
 * @param {number} contactId
 * @param {string} data
 * @returns {Promise<{msg: string, message_id: number}>}
 */
export async function sendMessage(contactId, data) {
    if (contactId === BOT_CONTACT_ID) {
        await sendToBot(data);
        return { msg: 'ok', message_id: Date.now() };
    }
    if (DEBUGGING) {
        return simulatedEnvironment.send_message(contactId, data);
    } else {
        try {
            const response = await fetch(`${SERVER_CONFIG.baseUrl}/chat/send_text`, {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({ receiver_id: contactId, content: data }),
                credentials: 'include'
            });
            if (!response.ok) {
                if (response.status === 401) {
                    throw new Error('401: Session expired');
                }
                const errorData = await response.json().catch(() => ({}));
                throw new Error(errorData.error || `Request failed: ${response.status}`);
            }
            return response.json();
        } catch (error) {
            if (error.message && error.message.includes('401')) {
                throw error;
            }
            console.error('Send message error:', error);
            throw new Error('Failed to send message. Please check your connection.');
        }
    }
}

/**
 * @returns {Set<number>}
 */
export function getPendingContactIds() {
    return simulatedEnvironment.pendingContactIds;
}

export { DEBUGGING, profilePictures as pfps, profilePictureStatus as pfps_status, BOT_CONTACT_ID };

// Export snake_case aliases for backward compatibility
export { getContacts as get_contacts, searchNewContacts as search_new, addToPending as add_to_pending, getPendingContactIds as get_pending_contact_ids, getMessages as get_messages, sendMessage as send_message, selfId as self_id, initSelfId as init_self_id };

if (DEBUGGING && DEBUGGING2) {
    setInterval(() => {
        simulatedEnvironment.receive_message(mockContacts[1].id, [`a`, `b`, `c`, `d`][Math.trunc(Math.random() * 4)]);
    }, 2000);
    for (let i = 0; i < 50; ++i) {
        simulatedEnvironment.receive_message(mockContacts[1].id, `no idea * ` + i.toString());
    }
}