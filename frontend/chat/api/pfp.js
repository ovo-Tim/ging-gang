import { SERVER_CONFIG } from '/chat/api/config.js';

/**
 * Upload/edit the current user's profile picture
 * @param {File} imageFile - The image file to upload
 * @returns {Promise<{msg: string}>}
 */
export async function uploadPfp(imageFile) {
    const formData = new FormData();
    formData.append('image', imageFile);

    try {
        const response = await fetch(`${SERVER_CONFIG.baseUrl}/pfp`, {
            method: 'POST',
            credentials: 'include',
            body: formData
        });

        if (!response.ok) {
            if (response.status === 401) {
                throw new Error('401: Session expired');
            }
            const errorData = await response.json().catch(() => ({ error: 'Unknown error' }));
            throw new Error(errorData.error || `Request failed: ${response.status}`);
        }

        return await response.json();
    } catch (error) {
        if (error.message && (error.message.includes('401') || error.message === 'Session expired')) {
            throw error;
        }
        console.error('Upload pfp error:', error);
        throw new Error(error.message || 'Failed to upload profile picture');
    }
}

/**
 * Get a user's profile picture URL
 * @param {number} userId - The user ID
 * @returns {string} The profile picture URL
 */
export function getPfpUrl(userId) {
    return `${SERVER_CONFIG.baseUrl}/pfp/${userId}`;
}
