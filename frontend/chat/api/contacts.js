import { Contact } from '/chat/models/Contact.js';
import { BOT_CONTACT_ID, BOT_CONTACT, getBotContact } from '/chat/api/bot.js';
import { fetchApi, DEBUGGING, DEBUGGING2, SERVER_CONFIG } from '/chat/api/config.js';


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
    return `/data/${Math.trunc(6 + Math.random() * 5)}.png`;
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
 * @returns {Promise<{friends: Contact[], pending: Contact[], sentPending: Contact[], blocked: Contact[], blockedBy: Contact[]}>}
 */
export async function getContacts() {
    let friends = [], pending = [], sentPending = [], blocked = [], blockedBy = [];
    if (!DEBUGGING) {
        // Fetch friends, pending requests, sent pending requests, blocked users, and blocked by users
        const [friendsRes, pendingRes, sentPendingRes, blockedRes, blockedByRes] = await Promise.all([
            fetchApi(`friends`),
            fetchApi(`friends/pending`),
            fetchApi(`friends/sent_pending`),
            fetchApi(`friends/blocked`),
            fetchApi(`friends/blocked_by`)
        ]);
        friends = friendsRes.friends || [];
        pending = pendingRes.pending || [];
        sentPending = sentPendingRes.sent_pending || [];
        blocked = blockedRes.blocked || [];
        blockedBy = blockedByRes.blocked_by || [];
        console.log('Friends:', friends, 'Pending:', pending, 'Sent Pending:', sentPending, 'Blocked:', blocked, 'Blocked By:', blockedBy);
        friends = friends.map((v) => {
            return new Contact(v);
        });
        pending = pending.map((v) => {
            return new Contact(v);
        });
        sentPending = sentPending.map((v) => {
            return new Contact(v);
        });
        blocked = blocked.map((v) => {
            return new Contact(v);
        });
        blockedBy = blockedBy.map((v) => {
            return new Contact(v);
        });
    } else {
        friends = simulatedEnvironment.friends;
        pending = simulatedEnvironment.pending;
        sentPending = [];
        blocked = [];
        blockedBy = [];
    }
    // Inject the chatbot so it appears as a friend
    const bot = getBotContact();
    friends = [bot, ...friends.filter((c) => c.id !== BOT_CONTACT_ID)];
    refreshPendingContacts();

    // Update pending IDs set for non-debugging mode
    if (!DEBUGGING) {
        if (!getPendingContactIds.pendingIds) {
            getPendingContactIds.pendingIds = new Set();
        }
        // Track all pending contacts (both sent and received)
        getPendingContactIds.pendingIds.clear();
        for (const p of pending) {
            getPendingContactIds.pendingIds.add(p.id);
        }
        for (const p of sentPending) {
            getPendingContactIds.pendingIds.add(p.id);
        }

        // Update sent pending IDs from backend
        sentPendingContactIds.clear();
        for (const p of sentPending) {
            sentPendingContactIds.add(p.id);
        }
    }

    return {
        friends,
        pending,
        sentPending,
        blocked,
        blockedBy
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
 * @returns {Promise<{success: boolean, msg?: string, error?: string}>}
 */
export async function addToPending(contactId) {
    if (DEBUGGING) {
        return simulatedEnvironment.addToPending(contactId);
    } else {
        try {
            const response = await fetch(`${SERVER_CONFIG.baseUrl}/friends/request`, {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({ target_user_id: contactId }),
                credentials: 'include',
                cache: 'no-store'
            });
            if (!response.ok) {
                if (response.status === 401) {
                    throw new Error('401: Session expired');
                }
                const errorData = await response.json().catch(() => ({}));
                throw new Error(errorData.error || `Request failed: ${response.status}`);
            }
            const data = await response.json();

            // Update pending IDs set immediately so the contact appears dimmed on canvas
            if (!getPendingContactIds.pendingIds) {
                getPendingContactIds.pendingIds = new Set();
            }
            getPendingContactIds.pendingIds.add(contactId);
            // Track that we sent this request
            addSentPendingContactId(contactId);

            return { success: true, msg: data.msg };
        } catch (error) {
            if (error.message && error.message.includes('401')) {
                throw error;
            }
            console.error('Send friend request error:', error);
            throw new Error(error.message || 'Failed to send friend request. Please check your connection.');
        }
    }
}

/**
 * @param {number} contactId
 * @returns {Promise<{success: boolean, msg?: string, error?: string}>}
 */
export async function acceptFriendRequest(contactId) {
    if (DEBUGGING) {
        // Mock implementation for debugging
        const index = simulatedEnvironment.pending.findIndex(c => c.id === contactId);
        if (index !== -1) {
            const contact = simulatedEnvironment.pending.splice(index, 1)[0];
            simulatedEnvironment.friends.push(contact);
            simulatedEnvironment.pendingContactIds.delete(contactId);
            return { success: true, msg: 'Friend request accepted' };
        }
        return { success: false, error: 'Friend request not found' };
    } else {
        try {
            const response = await fetch(`${SERVER_CONFIG.baseUrl}/friends/accept`, {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({ user_id: contactId }),
                credentials: 'include',
                cache: 'no-store'
            });
            if (!response.ok) {
                if (response.status === 401) {
                    throw new Error('401: Session expired');
                }
                const errorData = await response.json().catch(() => ({}));
                throw new Error(errorData.error || `Request failed: ${response.status}`);
            }
            const data = await response.json();

            // Remove from pending IDs set immediately
            if (getPendingContactIds.pendingIds) {
                getPendingContactIds.pendingIds.delete(contactId);
            }
            // Remove from sent pending if it was there
            removeSentPendingContactId(contactId);

            return { success: true, msg: data.msg };
        } catch (error) {
            if (error.message && error.message.includes('401')) {
                throw error;
            }
            console.error('Accept friend request error:', error);
            throw new Error(error.message || 'Failed to accept friend request. Please check your connection.');
        }
    }
}

/**
 * @param {number} contactId
 * @returns {Promise<{success: boolean, msg?: string, error?: string}>}
 */
export async function denyFriendRequest(contactId) {
    if (DEBUGGING) {
        // Mock implementation for debugging
        const index = simulatedEnvironment.pending.findIndex(c => c.id === contactId);
        if (index !== -1) {
            simulatedEnvironment.pending.splice(index, 1);
            simulatedEnvironment.pendingContactIds.delete(contactId);
            return { success: true, msg: 'Friend request denied' };
        }
        return { success: false, error: 'Friend request not found' };
    } else {
        try {
            const response = await fetch(`${SERVER_CONFIG.baseUrl}/friends/deny`, {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({ user_id: contactId }),
                credentials: 'include',
                cache: 'no-store'
            });
            if (!response.ok) {
                if (response.status === 401) {
                    throw new Error('401: Session expired');
                }
                const errorData = await response.json().catch(() => ({}));
                throw new Error(errorData.error || `Request failed: ${response.status}`);
            }
            const data = await response.json();

            // Remove from pending IDs set immediately
            if (getPendingContactIds.pendingIds) {
                getPendingContactIds.pendingIds.delete(contactId);
            }
            // Remove from sent pending if it was there
            removeSentPendingContactId(contactId);

            return { success: true, msg: data.msg };
        } catch (error) {
            if (error.message && error.message.includes('401')) {
                throw error;
            }
            console.error('Deny friend request error:', error);
            throw new Error(error.message || 'Failed to deny friend request. Please check your connection.');
        }
    }
}

/**
 * @returns {Set<number>}
 */
export function getPendingContactIds() {
    if (DEBUGGING) {
        return simulatedEnvironment.pendingContactIds;
    } else {
        // In non-debugging mode, we need to track pending IDs from the actual API response
        // This will be updated when getContacts() is called
        if (!getPendingContactIds.pendingIds) {
            getPendingContactIds.pendingIds = new Set();
        }
        return getPendingContactIds.pendingIds;
    }
}

// Initialize the pending IDs set for non-debugging mode
getPendingContactIds.pendingIds = null;

// Track sent pending requests (contacts where current user sent the request)
let sentPendingContactIds = new Set();

/**
 * @returns {Set<number>}
 */
export function getSentPendingContactIds() {
    return sentPendingContactIds;
}

/**
 * Mark a contact as having a sent pending request
 * @param {number} contactId
 */
export function addSentPendingContactId(contactId) {
    sentPendingContactIds.add(contactId);
}

/**
 * Remove a contact from sent pending requests
 * @param {number} contactId
 */
export function removeSentPendingContactId(contactId) {
    sentPendingContactIds.delete(contactId);
}

/**
 * Block a user
 * @param {number} contactId
 * @returns {Promise<{success: boolean, msg?: string, error?: string}>}
 */
export async function blockUser(contactId) {
    // Prevent blocking the bot
    if (contactId === BOT_CONTACT_ID) {
        throw new Error('Cannot block Profile Buddy');
    }

    if (DEBUGGING) {
        // Mock implementation for debugging
        return { success: true, msg: 'User blocked successfully' };
    } else {
        try {
            const response = await fetch(`${SERVER_CONFIG.baseUrl}/friends/block`, {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({ user_id: contactId }),
                credentials: 'include',
                cache: 'no-store'
            });
            if (!response.ok) {
                if (response.status === 401) {
                    throw new Error('401: Session expired');
                }
                const errorData = await response.json().catch(() => ({}));
                throw new Error(errorData.error || `Request failed: ${response.status}`);
            }
            const data = await response.json();

            // Remove from pending IDs set if it was there
            if (getPendingContactIds.pendingIds) {
                getPendingContactIds.pendingIds.delete(contactId);
            }
            // Remove from sent pending if it was there
            removeSentPendingContactId(contactId);

            return { success: true, msg: data.msg };
        } catch (error) {
            if (error.message && error.message.includes('401')) {
                throw error;
            }
            console.error('Block user error:', error);
            throw new Error(error.message || 'Failed to block user. Please check your connection.');
        }
    }
}

/**
 * Unblock a user
 * @param {number} contactId
 * @returns {Promise<{success: boolean, msg?: string, error?: string}>}
 */
export async function unblockUser(contactId) {
    if (DEBUGGING) {
        // Mock implementation for debugging
        return { success: true, msg: 'User unblocked successfully' };
    } else {
        try {
            const response = await fetch(`${SERVER_CONFIG.baseUrl}/friends/unblock`, {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({ user_id: contactId }),
                credentials: 'include',
                cache: 'no-store'
            });
            if (!response.ok) {
                if (response.status === 401) {
                    throw new Error('401: Session expired');
                }
                const errorData = await response.json().catch(() => ({}));
                throw new Error(errorData.error || `Request failed: ${response.status}`);
            }
            const data = await response.json();

            return { success: true, msg: data.msg };
        } catch (error) {
            if (error.message && error.message.includes('401')) {
                throw error;
            }
            console.error('Unblock user error:', error);
            throw new Error(error.message || 'Failed to unblock user. Please check your connection.');
        }
    }
}
