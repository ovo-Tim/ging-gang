import { Contact } from '../models/Contact.js';
import { BOT_CONTACT_ID, BOT_CONTACT, getBotContact } from './bot.js';
import { fetchApi, DEBUGGING, DEBUGGING2 } from './config.js';


// Mock data for debugging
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

function random_pfp() {
    if (Math.random() < 0.3)
        return null;
    return `../data/${Math.trunc(6 + Math.random() * 5)}.png`;
}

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
}

const simulatedEnvironment = new SimEnviron();
function refreshPendingContacts() {
    simulatedEnvironment.pendingContactIds.clear();
    for (let f of simulatedEnvironment.pending)
        simulatedEnvironment.pendingContactIds.add(f.id);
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
 * @returns {Set<number>}
 */
export function getPendingContactIds() {
    return simulatedEnvironment.pendingContactIds;
}
