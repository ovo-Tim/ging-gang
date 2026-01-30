import { Message } from '/chat/models/Message.js';
import { BOT_CONTACT_ID, openAiHistoryToMessages, sendToBot, getBotHistory, getBotState, ensureBotInitialHistory, startBotPolling } from '/chat/api/bot.js';
import { SERVER_CONFIG, DEBUGGING } from '/chat/api/config.js';
import { ensureWebSocket, getWsMessagesByContact, getWsLoadedContactIds, setSelfId, getSelfId } from '/chat/api/websocket.js';

// Mock environment for debugging
class SimEnviron {
    constructor() {
        /** @type {Map<number, Array<Message>>} */ this.chats = new Map();
    }
    /**
     * @param {number} other
     * @param {string} data
     */
    send_message(other, data) {
        if (!this.chats.has(other))
            this.chats.set(other, []);
        this.chats.get(other).push(new Message({ date: Date.now(), data: data, user_id: getSelfId() }));
        return true;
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

/**
 * Initialize self ID from server
 * @returns {Promise<number>}
 */
export async function initSelfId() {
    if (DEBUGGING) return getSelfId();

    try {
        const response = await fetch(`${SERVER_CONFIG.baseUrl}/me`, {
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
        setSelfId(next);
        return next;
    } catch (error) {
        if (error.message && error.message.includes('401')) {
            throw error;
        }
        // Network error or fetch failed
        throw new Error('Failed to connect to server. Please check your connection.');
    }
}

/**
 * @param {number} contactId
 * @returns {Promise<Array<Message>>}
*/
export async function getMessages(contactId) {
    if (contactId === BOT_CONTACT_ID) {
        const botState = getBotState();
        // If cookie history exists, don't send backend request - just return the cookie history
        if (botState.hasCookieHistory) {
            console.info('[bot] getMessages - cookie history exists, not sending backend request', {
                historyLen: getBotHistory().length
            });
            return openAiHistoryToMessages(getBotHistory(), getSelfId());
        }
        // No cookie history - fetch from backend
        if (!botState.initialized) {
            await ensureBotInitialHistory();
        }
        if (!botState.waitingForUser) {
            // Start polling if not already polling
            startBotPolling();
        }
        console.info('[bot] getMessages', {
            historyLen: getBotHistory().length,
            waitingForUser: botState.waitingForUser,
            initialized: botState.initialized
        });
        // When waitingForUser, do not hit the server; just return cached history.
        return openAiHistoryToMessages(getBotHistory(), getSelfId());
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
                    message_id: m?.message_id,
                    date: typeof m?.date === 'number'
                        ? m.date
                        : (m?.created_at ? Date.parse(m.created_at) : Date.now()),
                    data: m?.data ?? m?.content ?? '',
                    user_id: typeof m?.user_id === 'number'
                        ? m.user_id
                        : (typeof m?.sender_id === 'number' ? m.sender_id : contactId),
                    message_type: m?.message_type,
                }));
            }
            arr.sort((a, b) => (a.date || 0) - (b.date || 0));
            console.log(arr);
            // Keep a cache for anything else in the app that uses it, but don't use it to suppress HTTP.
            getWsMessagesByContact().set(contactId, arr);
            getWsLoadedContactIds().add(contactId);
            return [...arr];
        } catch (err) {
            if (err.message && err.message.includes('401')) {
                throw err;
            }
            // If HTTP fails, fall back to whatever we have in memory (if any).
            console.warn('HTTP get_messages request failed; falling back to cached messages', err);
            if (!getWsMessagesByContact().has(contactId)) {
                throw new Error('Failed to connect to server. Please check your connection.');
            }
            return [...getWsMessagesByContact().get(contactId)];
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
 *
 * @param {number} contactId
 * @param {File} file
 * @returns {Promise<{msg: string, message_id: number}>}
 */
export async function sendImage(contactId, file) {
    if (contactId === BOT_CONTACT_ID) {
        // Sending images to bot is not supported yet
        return { msg: 'not supported', message_id: 0 };
    }
    if (DEBUGGING) {
        // sending images in debug mode is not supported
        return { msg: 'not supported', message_id: 0 };
    } else {
        try {
            const formData = new FormData();
            formData.append('receiver_id', contactId);
            formData.append('image', file);

            const response = await fetch(`${SERVER_CONFIG.baseUrl}/chat/send_image`, {
                method: 'POST',
                body: formData,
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
            console.error('Send image error:', error);
            throw new Error('Failed to send image. Please check your connection.');
        }
    }
}
