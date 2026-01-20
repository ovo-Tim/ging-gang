const DEBUGGING = true;

// Get server config from global variable (set by config.js)
const SERVER_CONFIG = window.SERVER_CONFIG;

const /** @type {Map<number, HTMLImageElement>} */ pfps = new Map();
const /** @type {Map<number, 'loading' | 'ready' | 'broken'>} */ pfps_status = new Map();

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

const test_people = [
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

export let self_id = 0;

const gen = (/** @type {number} */ l) => String.fromCharCode(...new Array(l).fill().map(() => 97 + Math.trunc(Math.random() * 26)));
for (let i = 0; i < 20; ++i) {
    test_people.push({
        id: 5 + i,
        name: Math.random() > 0.5 ? gen(10) : (Math.random() > 0.2 ? `not gujiga` : `not mujica`),
        distance: Math.exp(Math.random() * 2) - 0.5,
        description: gen(20),
        pfp_url: random_pfp()
    });
}

class SimEnviron {
    constructor() {
        this.friends = [test_people[1], test_people[2]];
        this.pending = [test_people[3], test_people[4]];
        // Track pending contact IDs (in-memory storage for debugging mode)
        /** @type {Set<number>} */ this.pendingContactIds = new Set();
        /** @type {Map<number, Array<Message>>} */ this.chats = new Map();
    }
    searchContacts() {
        const data = [];
        for (let i = 0; i < 20; ++i)
            data.push(test_people[i + 5]);
        return data;
    }
    addToPending(contactId) {
        console.log(`add to pending ${contactId}`);
        this.pending.push(test_people[contactId]);
        return { success: true };
    }
    /**
     * @param {number} other
     * @param {string} data
     */
    send_message(other, data) {
        if (!this.chats.has(other))
            this.chats.set(other, []);
        this.chats.get(other).push(new Message({ date: Date.now(), data: data, user_id: self_id }));
        return true;
    }
    /**
     * @param {number} other
     * @param {string} data
     */
    recieve_message(other, data) {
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
function refresh_pending_contacts() {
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

function getWsUrl() {
    // Prefer explicit host/port to ensure cookies flow with same origin
    const host = SERVER_CONFIG?.host;
    const port = SERVER_CONFIG?.port;
    if (!host) throw new Error('SERVER_CONFIG.host is not defined');
    return `ws://${host}${port ? `:${port}` : ''}/msg_handle_ws`;
}

function ensureWebSocket() {
    if (wsReadyPromise) return wsReadyPromise;
    wsReadyPromise = new Promise((resolve, reject) => {
        try {
            wsClient = new WebSocket(getWsUrl());
        } catch (err) {
            wsReadyPromise = null;
            return reject(err);
        }

        wsClient.onopen = () => resolve(wsClient);
        wsClient.onerror = (event) => {
            console.error('WebSocket error', event);
            wsReadyPromise = null;
            reject(new Error('WebSocket connection failed'));
        };
        wsClient.onclose = () => {
            wsReadyPromise = null;
        };
        wsClient.onmessage = (event) => {
            try {
                const parsed = typeof event.data === 'string' ? JSON.parse(event.data) : event.data;
                const payload = parsed?.NewMessage || parsed?.payload || parsed?.data || parsed;
                if (!payload || !payload.sender_id || !payload.receiver_id) return;
                // Determine peer (the other participant)
                const peerId = payload.sender_id === self_id ? payload.receiver_id : payload.sender_id;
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

async function requestExampleSite(path) {
    const response = await fetch(`${SERVER_CONFIG.baseUrl}/${path}`, {
        credentials: 'include'
    });
    if (!response.ok) {
        throw new Error(`Request failed: ${response.status}`);
    }
    return response.json();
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
        this.name = options.name;
        this.distance = options.distance || Infinity;
        this.description = options.description || '';
        this.pfp_url = options.pfp_url || null;
        if (!pfps.has(this.id)) {
            let img = new Image();
            img.src = this.pfp_url;
            pfps.set(this.id, img);
            pfps_status.set(this.id, 'loading');
            img.onload = () => {
                pfps_status.set(this.id, 'ready');
            };
            img.onerror = () => {
                pfps_status.set(this.id, 'broken');
            };
        }
    }
    /**
     * @param {number} weird_hash_mul
     */
    get_random_generated_position(weird_hash_mul) {
        let r = 0;
        for (let i = 0; i < this.name.length; ++i)
            r = (r * weird_hash_mul + this.name.charCodeAt(i) * 0.6) % (Math.PI * 2);
        for (let i = 0; i < this.description.length; ++i)
            r = (r * weird_hash_mul + this.description.charCodeAt(i) * 0.6) % (Math.PI * 2);
        return [this.distance * Math.sin(r), this.distance * Math.cos(r)];
    }
}

/**
 * @returns {Promise<{friends: Contact[], pending: Contact[]}>}
 */
export async function get_contacts() {
    let friends = [], pending = [];
    if (!DEBUGGING) {
        let res = await requestExampleSite(`contacts`);
        friends = res.friends;
        pending = res.pending;
    } else {
        friends = simulatedEnvironment.friends;
        pending = simulatedEnvironment.pending;
    }
    refresh_pending_contacts();
    return { friends, pending };
}

export async function search_new() {
    const data = DEBUGGING ? simulatedEnvironment.searchContacts() : await requestExampleSite('search_new');
    return data.map(contact => new Contact(contact));
}

/**
 * @param {number} contactId
 * @returns {Promise<{success: boolean}>}
 */
export async function add_to_pending(contactId) {
    if (DEBUGGING) {
        return simulatedEnvironment.addToPending(contactId);
    } else {
        const response = await fetch(`${SERVER_CONFIG.baseUrl}/add_to_pending`, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ contactId }),
            credentials: 'include'
        });
        if (!response.ok) {
            throw new Error(`Request failed: ${response.status}`);
        }
        return response.json();
    }
}

/**
 * @param {number} contactId
 * @returns {Promise<Array<Message>>}
*/
export async function get_messages(contactId) {
    if (DEBUGGING) {
        return simulatedEnvironment.get_messages(contactId);
    } else {
        await ensureWebSocket();
        if (!wsMessagesByContact.has(contactId)) {
            wsMessagesByContact.set(contactId, []);
        }
        // Return a shallow copy to avoid external mutation
        return [...wsMessagesByContact.get(contactId)];
    }
}

/**
 *
 * @param {number} contactId
 * @param {string} data
 * @returns {Promise<{success: boolean}>}
 */
export async function send_message(contactId, data) {
    if (DEBUGGING) {
        return simulatedEnvironment.send_message(contactId, data);
    } else {
        const response = await fetch(`${SERVER_CONFIG.baseUrl}/send_message`, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ contactId, data }),
            credentials: 'include'
        });
        if (!response.ok) {
            throw new Error(`Request failed: ${response.status}`);
        }
        return response.json();
    }
}

/**
 * @returns {Set<number>}
 */
export function get_pending_contact_ids() {
    return simulatedEnvironment.pendingContactIds;
}

export { DEBUGGING, pfps, pfps_status };

setInterval(() => {
    simulatedEnvironment.recieve_message(test_people[1].id, [`a`, `b`, `c`, `d`][Math.trunc(Math.random() * 4)]);
}, 2000);
for (let i = 0; i < 50; ++i) {
    simulatedEnvironment.recieve_message(test_people[1].id, `no idea * ` + i.toString());
}