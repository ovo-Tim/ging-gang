import { appState } from '/chat/state/appState.js';
import { format_time_elapsed } from '/chat/utils/timeFormatter.js';
import { getMessages } from '/chat/api/messages.js';
import { getSelfId } from '/chat/api/websocket.js';
import { SERVER_CONFIG } from '/chat/api/config.js';

// Export getSelfId for use in main.js if needed
export { getSelfId };

let mid_panel_chats;

export function initMessagePanel(elements) {
    mid_panel_chats = elements.mid_panel_chats;
}

/**
 * @param {boolean} [clear_only=false]
 */
export async function update_mid_panel(clear_only = false) {
    if (clear_only) {
        mid_panel_chats.innerHTML = ``;
        return;
    }
    const selected_userId = appState.getSelectedUserId();
    if (selected_userId === null)
        return;
    let bottom = scroll_at_bottom();
    console.log(`get messages`);
    let data;
    try {
        data = await getMessages(selected_userId);
    } catch (err) {
        console.error('Failed to get messages:', err);
        if (err.message && err.message.includes('401')) {
            throw err; // Let error handler deal with it
        }
        return;
    }
    const self_id = getSelfId();
    const contacts_by_id = appState.contacts_by_id;
    
    for (let i = 0; i < data.length; ++i) {
        let /** @type {HTMLDivElement} */ node = null;
        const is_from_self = data[i].user_id === self_id;
        const message_user_id = data[i].user_id;
        let contact = contacts_by_id.get(message_user_id);
        if (is_from_self) {
            // For messages from ourselves, show "You"
            // Use contact from contacts_by_id if available, otherwise create one with proper pfp_url
            if (!contact) {
                contact = { 
                    name: 'You', 
                    pfp_url: `${SERVER_CONFIG.baseUrl}/pfp/${message_user_id}?t=${Date.now()}`
                };
            } else if (!contact.pfp_url) {
                // Ensure pfp_url is set even if contact exists but doesn't have pfp_url
                contact.pfp_url = `${SERVER_CONFIG.baseUrl}/pfp/${message_user_id}?t=${Date.now()}`;
            }
        } else {
            // For messages from the selected contact, use their info
            contact = contact || contacts_by_id.get(selected_userId) || { name: 'Unknown', pfp_url: null };
        }

        if (mid_panel_chats.children.length <= i) {
            node = document.createElement(`div`);
            node.classList.add(`message`);
            node.innerHTML = `
                <div class="message-pfp"></div>
                <div class="message-content">
                    <div class="message-header">
                        <span class="message-username"></span>
                        <span class="message-time"></span>
                    </div>
                    <div class="message-text"></div>
                </div>
            `;
        } else {
            node = mid_panel_chats.children[i];
            // Ensure node has the new structure (for backward compatibility)
            if (!node.querySelector('.message-content')) {
                node.innerHTML = `
                    <div class="message-pfp"></div>
                    <div class="message-content">
                        <div class="message-header">
                            <span class="message-username"></span>
                            <span class="message-time"></span>
                        </div>
                        <div class="message-text"></div>
                    </div>
                `;
            }
        }

        // Remove background color differences
        node.style.backgroundColor = ``;

        // Update profile picture
        const pfpElement = node.querySelector('.message-pfp');
        if (pfpElement) {
            // Always use pfp_url (which defaults to /pfp/{user_id} if null)
            let pfpUrl = contact.pfp_url || `${SERVER_CONFIG.baseUrl}/pfp/${message_user_id}`;
            // Add cache busting timestamp if URL doesn't already have one
            if (!pfpUrl.includes('?t=')) {
                pfpUrl = `${pfpUrl}?t=${Date.now()}`;
            }

            // Check if image already exists and compare base URL (without timestamp)
            const existingImg = pfpElement.querySelector('img');
            const currentPfpUrl = existingImg?.getAttribute('data-pfp-url') || '';
            // Extract base URL (without query params) for comparison
            const basePfpUrl = pfpUrl.split('?')[0];
            const baseCurrentPfpUrl = currentPfpUrl.split('?')[0];
            
            // Only update if base URL changed (ignore timestamp differences)
            if (existingImg && baseCurrentPfpUrl === basePfpUrl && baseCurrentPfpUrl !== '') {
                // Image already exists with correct base URL, but update timestamp to force refresh
                existingImg.src = pfpUrl;
                existingImg.setAttribute('data-pfp-url', pfpUrl);
            } else {
                // URL changed or image doesn't exist - recreate
                pfpElement.innerHTML = '';
                const img = document.createElement('img');
                img.src = pfpUrl;
                img.setAttribute('data-pfp-url', pfpUrl);
                img.alt = contact.name;
                img.onerror = () => {
                    // Fallback to initial if image fails to load
                    pfpElement.innerHTML = '';
                    pfpElement.textContent = contact.name.charAt(0).toUpperCase();
                };
                pfpElement.appendChild(img);
            }
        }

        // Update username
        const usernameElement = node.querySelector('.message-username');
        if (usernameElement) {
            usernameElement.textContent = contact.name;
        }

        // Update time
        const timeElement = node.querySelector('.message-time');
        if (timeElement && data[i].date) {
            const timestamp = typeof data[i].date === 'number' ? data[i].date : Date.parse(data[i].date);
            timeElement.textContent = format_time_elapsed(timestamp);
        }

        // Update message text with markdown rendering
        const textElement = node.querySelector('.message-text');
        if (textElement) {
            if (data[i].message_type === 'image') {
                const imageId = data[i].message_id;
                textElement.innerHTML = `<img src="${SERVER_CONFIG.baseUrl}/chat/image/${imageId}" alt="Image" style="max-width: 100%; border-radius: 8px;">`;
            } else {
                const messageText = data[i].data || '';
                // Check if marked is available (from CDN)
                if (typeof marked !== 'undefined') {
                    // Configure marked to use breaks for single line breaks
                    marked.setOptions({
                        breaks: true,
                        gfm: true
                    });
                    textElement.innerHTML = marked.parse(messageText);
                } else {
                    // Fallback to plain text if marked is not available
                    textElement.textContent = messageText;
                }
            }
        }

        if (mid_panel_chats.children.length <= i) {
            mid_panel_chats.appendChild(node);
        }
    }
    for (let i = mid_panel_chats.children.length - 1; i >= data.length; --i)
        mid_panel_chats.removeChild(mid_panel_chats.children[i]);
    if (bottom)
        scroll_to_bottom();
}

export function scroll_to_bottom() {
    mid_panel_chats.scroll(0, mid_panel_chats.scrollHeight - mid_panel_chats.clientHeight);
}

function scroll_at_bottom() {
    return mid_panel_chats.scrollTop > mid_panel_chats.scrollHeight - mid_panel_chats.clientHeight - 100;
}
