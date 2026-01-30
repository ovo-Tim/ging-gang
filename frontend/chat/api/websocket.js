import { Message } from '/chat/models/Message.js';
import { getWsUrl } from '/chat/api/config.js';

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

let selfId = 0;

export function setSelfId(id) {
    selfId = id;
}

export function getSelfId() {
    return selfId;
}

export function getWsMessagesByContact() {
    return wsMessagesByContact;
}

export function getWsLoadedContactIds() {
    return wsLoadedContactIds;
}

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

export function ensureWebSocket() {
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
export async function wsSendRequest(obj, timeoutMs = 5000) {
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
