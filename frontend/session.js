// Session management utility
// Stores and retrieves session ID for authenticated requests

const SESSION_STORAGE_KEY = 'session_id';

/**
 * Store session ID from Set-Cookie header or cookie string
 * @param {string} cookieString - The Set-Cookie header value or cookie string like "id=value" or "id=value: HttpOnly; ..."
 */
function storeSessionId(cookieString) {
    if (!cookieString) return;
    
    // Parse cookie string: "id=k8iHbA_8kJ_TjgZYzFxLNQ: HttpOnly; SameSite=Strict; Path=/; Max-Age=604800"
    // or just "id=k8iHbA_8kJ_TjgZYzFxLNQ"
    // Extract the id value (stop at colon or semicolon)
    const match = cookieString.match(/id=([^;:]+)/);
    if (match && match[1]) {
        const sessionId = match[1].trim();
        localStorage.setItem(SESSION_STORAGE_KEY, sessionId);
        console.log('Session ID stored:', sessionId);
        return sessionId;
    }
    return null;
}

/**
 * Try to extract session ID from document.cookie
 * @returns {string|null} The session ID or null if not found
 */
function extractSessionIdFromCookies() {
    const cookies = document.cookie;
    if (!cookies) return null;
    
    const match = cookies.match(/id=([^;]+)/);
    if (match && match[1]) {
        return match[1].trim();
    }
    return null;
}

/**
 * Get stored session ID
 * @returns {string|null} The session ID or null if not found
 */
function getSessionId() {
    return localStorage.getItem(SESSION_STORAGE_KEY);
}

/**
 * Clear stored session ID (for logout)
 */
function clearSessionId() {
    localStorage.removeItem(SESSION_STORAGE_KEY);
}

/**
 * Wrapper for fetch that automatically includes session ID cookie
 * @param {string} url - The URL to fetch
 * @param {RequestInit} options - Fetch options
 * @returns {Promise<Response>} The fetch response
 */
async function authenticatedFetch(url, options = {}) {
    const sessionId = getSessionId();
    
    // Merge headers
    const headers = new Headers(options.headers || {});
    
    // Add Cookie header if session ID exists
    if (sessionId) {
        headers.set('Cookie', `id=${sessionId}`);
    }
    
    // Create new options with merged headers
    // Note: Not using credentials: 'include' because server uses wildcard CORS (*)
    // When credentials mode is 'include', server must specify exact origin, not wildcard
    // Since we're manually setting the Cookie header, we don't need credentials mode
    const newOptions = {
        ...options,
        headers: headers
    };
    
    return fetch(url, newOptions);
}

// Make functions available globally
if (typeof window !== 'undefined') {
    window.SessionManager = {
        storeSessionId,
        getSessionId,
        clearSessionId,
        authenticatedFetch,
        extractSessionIdFromCookies
    };
}

