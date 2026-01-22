import { appState } from '../state/appState.js';
import { format_time_elapsed } from '../utils/timeFormatter.js';
import { getMessages } from '../api/messages.js';
import { getSelfId } from '../api/websocket.js';
import { SERVER_CONFIG } from '../api/config.js';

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
            contact = contact || { name: 'You', pfp_url: null };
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
            // Always use pfp_url (which defaults to /pfp/default if null)
            const pfpUrl = contact.pfp_url || `${SERVER_CONFIG.baseUrl}/pfp/default`;

            // Check if image already exists and has the correct URL (using data attribute to avoid URL normalization issues)
            const existingImg = pfpElement.querySelector('img');
            const currentPfpUrl = existingImg?.getAttribute('data-pfp-url');
            if (existingImg && currentPfpUrl === pfpUrl) {
                // Image already exists with correct URL, no need to recreate
            } else {
                // Only recreate if URL changed or image doesn't exist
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
