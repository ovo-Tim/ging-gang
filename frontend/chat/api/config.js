/**
 * API configuration and helper functions
 */

// Get server config from global variable (set by config.js)
const SERVER_CONFIG = window.SERVER_CONFIG;

const DEBUGGING = false;
const DEBUGGING2 = false;

export { DEBUGGING, DEBUGGING2, SERVER_CONFIG };

export function getHttpBaseUrl() {
    // Prefer explicit host/port to ensure cookies flow with same origin.
    const host = SERVER_CONFIG?.host;
    const port = SERVER_CONFIG?.port;
    if (host) return `http://${host}${port ? `:${port}` : ''}`;
    if (SERVER_CONFIG?.baseUrl) return String(SERVER_CONFIG.baseUrl).replace(/\/+$/, '');
    throw new Error('SERVER_CONFIG.host (or SERVER_CONFIG.baseUrl) is not defined');
}

export function getWsUrl() {
    // Prefer explicit host/port to ensure cookies flow with same origin
    const host = SERVER_CONFIG?.host;
    const port = SERVER_CONFIG?.port;
    if (!host) throw new Error('SERVER_CONFIG.host is not defined');
    return `ws://${host}${port ? `:${port}` : ''}/msg_handle_ws`;
}

export async function fetchApi(path) {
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
