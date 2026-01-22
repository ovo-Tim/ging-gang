/**
 * Format elapsed time (e.g., "5secs ago", "2mins ago", "1hr ago")
 * @param {number} timestamp - Unix timestamp in milliseconds
 * @returns {string}
 */
export function format_time_elapsed(timestamp) {
    if (!timestamp || isNaN(timestamp)) return 'unknown';

    const now = Date.now();
    const elapsed = now - timestamp;

    // Handle future timestamps or invalid data
    if (elapsed < 0) return 'just now';

    const seconds = Math.floor(elapsed / 1000);
    const minutes = Math.floor(seconds / 60);
    const hours = Math.floor(minutes / 60);
    const days = Math.floor(hours / 24);
    const weeks = Math.floor(days / 7);
    const months = Math.floor(days / 30);
    const years = Math.floor(days / 365);

    if (years > 0) return `${years}yr${years > 1 ? 's' : ''} ago`;
    if (months > 0) return `${months}mo${months > 1 ? 's' : ''} ago`;
    if (weeks > 0) return `${weeks}wk${weeks > 1 ? 's' : ''} ago`;
    if (days > 0) return `${days}day${days > 1 ? 's' : ''} ago`;
    if (hours > 0) return `${hours}hr${hours > 1 ? 's' : ''} ago`;
    if (minutes > 0) return `${minutes}min${minutes > 1 ? 's' : ''} ago`;
    if (seconds > 0) return `${seconds}sec${seconds > 1 ? 's' : ''} ago`;
    return 'just now';
}
