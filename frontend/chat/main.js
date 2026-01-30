// Main entry point - coordinates all modules

import { appState } from '/chat/state/appState.js';
import { profilePictures as pfps, profilePictureStatus as pfps_status } from '/chat/models/profilePictures.js';
import { BOT_CONTACT_ID, clearBotHistory } from '/chat/api/bot.js';
import { getContacts } from '/chat/api/contacts.js';
import { sendMessage, initSelfId, sendImage } from '/chat/api/messages.js';
import { setSelfId } from '/chat/api/websocket.js';
import { uploadPfp } from '/chat/api/pfp.js';
import { initErrorHandler, show_error, handle_auth_error, handle_connection_error } from '/chat/ui/errorHandler.js';
import { initContactList, render_contact_list, set_active_contacts_view } from '/chat/ui/contactList.js';
import { initMessagePanel, update_mid_panel, scroll_to_bottom } from '/chat/ui/messagePanel.js';

// DOM element references
const left_panel = document.querySelector('.left_panel');
const mid_panel = document.querySelector('.mid_panel');
const right_panel = document.querySelector('.right_panel');
const find_friends_btn = document.querySelector('#find-friends-btn');
const detail_name = document.querySelector('#detail-name');
const detail_id = document.querySelector('#detail-id');
const detail_description = document.querySelector('#detail-description');
const textarea = document.querySelector('.mid_panel_new_chat_enter');
const send_btn = document.querySelector('#send-btn');
const attach_file_btn = document.querySelector('#attach-file-btn');
const image_file_input = document.querySelector('#image-file-input');
const mid_panel_new_chat = document.querySelector('.mid_panel_new_chat');
const logout_btn = document.querySelector('#logout-btn');
const clear_bot_history_btn = document.querySelector('#clear-bot-history-btn');
const user_name_card = document.querySelector('#user-name-card');
const user_name_display = document.querySelector('#user-name-display');
const user_name_card_avatar = document.querySelector('#user-name-card-avatar');
const user_name_card_avatar_img = document.querySelector('#user-name-card-avatar-img');
const user_name_card_initial = document.querySelector('#user-name-card-initial');
const profile_card_overlay = document.querySelector('#profile-card-overlay');
const profile_card_close = document.querySelector('#profile-card-close');
const profile_card_cancel = document.querySelector('#profile-card-cancel');
const pfp_file_input = document.querySelector('#pfp-file-input');
const profile_picture_preview = document.querySelector('#profile-picture-preview');
const profile_picture_img = document.querySelector('#profile-picture-img');
const profile_picture_placeholder = document.querySelector('#profile-picture-placeholder');
const profile_user_id = document.querySelector('#profile-user-id');
const profile_nickname = document.querySelector('#profile-nickname');
const profile_email = document.querySelector('#profile-email');
const profile_card_error = document.querySelector('#profile-card-error');
const profile_card_error_text = document.querySelector('#profile-card-error-text');
const profile_customized_description = document.querySelector('#profile-customized-description');
const profile_card_save = document.querySelector('#profile-card-save');
const sidebar_resize_handle = document.querySelector('#sidebar-resize-handle');

// Sidebar resize functionality
function initSidebarResize() {
    const STORAGE_KEY = 'sidebar-width';
    const MIN_WIDTH = 200;
    const MAX_WIDTH = 600;
    
    // Load saved width from localStorage
    const savedWidth = localStorage.getItem(STORAGE_KEY);
    if (savedWidth) {
        const width = parseInt(savedWidth, 10);
        if (width >= MIN_WIDTH && width <= MAX_WIDTH) {
            document.documentElement.style.setProperty('--sidebar-width', `${width}px`);
        }
    }
    
    let isResizing = false;
    let startX = 0;
    let startWidth = 0;
    
    function startResize(e) {
        isResizing = true;
        startX = e.clientX;
        startWidth = parseInt(getComputedStyle(document.documentElement).getPropertyValue('--sidebar-width'), 10);
        sidebar_resize_handle.classList.add('resizing');
        document.body.style.cursor = 'col-resize';
        document.body.style.userSelect = 'none';
        e.preventDefault();
    }
    
    function doResize(e) {
        if (!isResizing) return;
        
        const diff = e.clientX - startX;
        let newWidth = startWidth + diff;
        
        // Constrain width
        newWidth = Math.max(MIN_WIDTH, Math.min(MAX_WIDTH, newWidth));
        
        document.documentElement.style.setProperty('--sidebar-width', `${newWidth}px`);
    }
    
    function stopResize() {
        if (!isResizing) return;
        
        isResizing = false;
        sidebar_resize_handle.classList.remove('resizing');
        document.body.style.cursor = '';
        document.body.style.userSelect = '';
        
        // Save width to localStorage
        const currentWidth = parseInt(getComputedStyle(document.documentElement).getPropertyValue('--sidebar-width'), 10);
        localStorage.setItem(STORAGE_KEY, currentWidth.toString());
    }
    
    sidebar_resize_handle.addEventListener('mousedown', startResize);
    document.addEventListener('mousemove', doResize);
    document.addEventListener('mouseup', stopResize);
}

// Initialize error handler
initErrorHandler({
    error_overlay: document.querySelector('#error-overlay'),
    error_title: document.querySelector('#error-title'),
    error_message: document.querySelector('#error-message'),
    error_retry: document.querySelector('#error-retry'),
    error_login: document.querySelector('#error-login'),
    error_close: document.querySelector('#error-close')
});

// Initialize contact list
initContactList({
    contact_list: document.querySelector('#contact-list'),
    friends_tab_btn: document.querySelector('#friends-tab'),
    pending_tab_btn: document.querySelector('#pending-tab'),
    blocked_tab_btn: document.querySelector('#blocked-tab'),
    contacts_search: document.querySelector('#contacts-search')
}, async (contact) => {
    await display_contact_details(contact);
}, () => {
    // Callback to refresh contacts when friend requests are accepted/denied
    update_left_panel();
});

// Initialize message panel
initMessagePanel({
    mid_panel_chats: document.querySelector('.mid_panel_chats')
});

// Helper functions
function has_value(value) {
    return !(value === undefined || value === null || value === '');
}

function update_detail(element, value, fallback) {
    if (has_value(value)) {
        element.textContent = value;
        element.classList.remove('detail-placeholder');
    } else {
        element.textContent = fallback;
        element.classList.add('detail-placeholder');
    }
}

async function display_contact_details(contact) {
    update_detail(detail_name, contact.name, 'Unknown contact');
    const id_value = contact.id !== undefined ? String(contact.id) : '';
    update_detail(detail_id, id_value, '—');
    update_detail(detail_description, contact.description, 'No description provided.');
    set_right_panel_visibility(true);
    // Add contact to lookup map
    appState.contacts_by_id.set(contact.id, contact);

    const isNewContact = contact.id !== appState.getSelectedUserId();
    appState.setSelectedUserId(contact.id);

    if (isNewContact) {
        await update_mid_panel(true);
        await update_mid_panel();
    } else if (contact.id === BOT_CONTACT_ID) {
        await update_mid_panel();
    }

    // Show clear history button only for bot contact
    if (clear_bot_history_btn) {
        const isBot = contact.id === BOT_CONTACT_ID;
        clear_bot_history_btn.style.display = isBot ? 'block' : 'none';
        // Add/remove class to adjust textarea width
        if (mid_panel_new_chat) {
            if (isBot) {
                mid_panel_new_chat.classList.add('has-clear-btn');
            } else {
                mid_panel_new_chat.classList.remove('has-clear-btn');
            }
        }
    }
}

function apply_right_panel_visibility() {
    if (appState.getRightPanelVisible()) {
        right_panel.classList.remove('hide');
        mid_panel.classList.add(`narrow`);
    } else {
        right_panel.classList.add('hide');
        mid_panel.classList.remove(`narrow`);
    }
}

function set_right_panel_visibility(next_state) {
    appState.setRightPanelVisible(next_state);
    apply_right_panel_visibility();
}


function set_chat_input_enabled() {
    const isBot = appState.getSelectedUserId() === BOT_CONTACT_ID;
    const isGenerating = appState.getLLMGenerating();
    
    // Disable input if we are chatting with bot and it's generating
    const should_disable = isBot && isGenerating;
    
    send_btn.disabled = should_disable;
    
    if (should_disable) {
        textarea.placeholder = 'Generating response...';
    } else {
        textarea.placeholder = 'enter something...';
    }
}

async function UIsend_message() {
    const selected_userId = appState.getSelectedUserId();
    if (selected_userId === BOT_CONTACT_ID && appState.getLLMGenerating()) {
        return;
    }
    if (selected_userId !== null && textarea.value !== ``) {
        try {
            if (await sendMessage(selected_userId, textarea.value)) {
                textarea.value = ``;
            }
            await update_mid_panel();
            scroll_to_bottom();
        } catch (err) {
            console.error('Failed to send message:', err);
            if (err.message && err.message.includes('401')) {
                handle_auth_error();
            } else {
                show_error('Send Failed', 'Unable to send message. Please check your connection and try again.');
            }
        }
    }
}

async function UIsend_image(file) {
    const selected_userId = appState.getSelectedUserId();
    if (selected_userId !== null) {
        try {
            await sendImage(selected_userId, file);
            await update_mid_panel();
            scroll_to_bottom();
        } catch (err) {
            console.error('Failed to send image:', err);
            if (err.message && err.message.includes('401')) {
                handle_auth_error();
            } else {
                show_error('Send Failed', 'Unable to send image. Please check your connection and try again.');
            }
        }
    }
}

function update_left_panel() {
    getContacts().then(split => {
        appState.setContactsByStatus(split);
        render_contact_list();
    }).catch(error => {
        console.error('Failed to fetch contacts:', error);
        show_error('Connection Error', 'Unable to fetch contacts. Please check your connection and try again.');
    });
}

// Event listeners
send_btn.addEventListener(`click`, (e) => {
    UIsend_message();
});

attach_file_btn.addEventListener('click', () => {
    image_file_input.click();
});

image_file_input.addEventListener('change', async (e) => {
    const file = e.target.files?.[0];
    if (!file) {
        return;
    }
    // Reset file input so the same file can be selected again
    e.target.value = '';

    await UIsend_image(file);
});


textarea.addEventListener(`input`, (e) => {
    textarea.style.height = 'auto';
    textarea.style.height = textarea.scrollHeight + 'px';
});

textarea.addEventListener(`keydown`, (e) => {
    if (e.key.toLowerCase() === `enter`) {
        UIsend_message();
        e.preventDefault();
    }
});

// Navigate to find friends page
find_friends_btn.addEventListener('click', () => {
    window.location.href = '/find/';
});

// Logout functionality
logout_btn?.addEventListener('click', async () => {
    try {
        const response = await fetch(`${window.SERVER_CONFIG.baseUrl}/logout`, {
            method: 'POST',
            credentials: 'include',
            cache: 'no-store'
        });
        clearBotHistory(); // Clear bot chat history cookie
        // Redirect to login page regardless of response status
        window.location.href = '/login/';
    } catch (error) {
        console.error('Logout error:', error);
        // Still redirect to login page even if request fails
        window.location.href = '/login/';
    }
});

// Clear bot history functionality
clear_bot_history_btn?.addEventListener('click', async () => {
    const selected_userId = appState.getSelectedUserId();
    if (selected_userId !== BOT_CONTACT_ID) {
        return; // Only allow clearing when bot is selected
    }

    // Disable button during operation
    clear_bot_history_btn.disabled = true;
    clear_bot_history_btn.textContent = 'Clearing...';

    try {
        await clearBotHistory();
        // Clear the chat display
        await update_mid_panel(true);
        // Refresh to show new conversation
        await update_mid_panel();
        scroll_to_bottom();
    } catch (err) {
        console.error('Failed to clear bot history:', err);
        show_error('Clear Failed', 'Unable to clear chat history. Please try again.');
    } finally {
        clear_bot_history_btn.disabled = false;
        clear_bot_history_btn.textContent = 'Clear History';
    }
});

// Profile card functionality
async function loadUserInfo() {
    try {
        const response = await fetch(`${window.SERVER_CONFIG.baseUrl}/me`, {
            method: 'GET',
            credentials: 'include',
            cache: 'no-store',
        });
        if (!response.ok) {
            if (response.status === 401) {
                handle_auth_error();
                return null;
            }
            throw new Error(`Failed to load user info: ${response.status}`);
        }
        const data = await response.json();
        return data?.user || null;
    } catch (error) {
        console.error('Failed to load user info:', error);
        show_error('Load Failed', 'Unable to load user information. Please try again.');
        return null;
    }
}

function updateProfilePictureDisplay(user, userId) {
    const pfpUrl = `${window.SERVER_CONFIG.baseUrl}/pfp/${userId}?t=${Date.now()}`;
    profile_picture_img.src = pfpUrl;
    
    // Set placeholder with first letter of nickname
    if (user && user.nickname) {
        profile_picture_placeholder.textContent = user.nickname.charAt(0).toUpperCase();
    }
    
    profile_picture_img.onload = () => {
        profile_picture_img.classList.add('show');
        profile_picture_preview.classList.add('has-image');
    };
    profile_picture_img.onerror = () => {
        profile_picture_img.classList.remove('show');
        profile_picture_preview.classList.remove('has-image');
    };
}

function updateUserNameCard(user) {
    if (!user_name_display || !user_name_card_avatar || !user_name_card_avatar_img || !user_name_card_initial) return;
    const name = user?.nickname || '—';
    user_name_display.textContent = name;
    user_name_card_initial.textContent = name !== '—' ? name.charAt(0).toUpperCase() : '—';
    if (user?.id) {
        const pfpUrl = `${window.SERVER_CONFIG.baseUrl}/pfp/${user.id}?t=${Date.now()}`;
        user_name_card_avatar_img.alt = name;
        user_name_card_avatar_img.src = pfpUrl;
        user_name_card_avatar_img.onload = () => {
            user_name_card_avatar_img.style.display = 'block';
            user_name_card_avatar.classList.add('has-image');
        };
        user_name_card_avatar_img.onerror = () => {
            user_name_card_avatar_img.style.display = 'none';
            user_name_card_avatar.classList.remove('has-image');
        };
    } else {
        user_name_card_avatar_img.style.display = 'none';
        user_name_card_avatar.classList.remove('has-image');
    }
}

async function showProfileCard() {
    const user = await loadUserInfo();
    if (!user) {
        return;
    }

    // Update user info in card
    profile_user_id.textContent = user.id || '—';
    profile_nickname.textContent = user.nickname || '—';
    profile_email.textContent = user.email || '—';
    profile_customized_description.value = user.description || '';

    // Update profile picture
    updateProfilePictureDisplay(user, user.id);

    // Update sidebar user-name card
    updateUserNameCard(user);

    // Show the card
    profile_card_overlay.classList.add('show');
}

function hideProfileCard() {
    profile_card_overlay.classList.remove('show');
    pfp_file_input.value = '';
    hideProfileCardError();
}

function showProfileCardError(message) {
    profile_card_error_text.textContent = message;
    profile_card_error.style.display = 'flex';
    // Auto-hide after 5 seconds
    setTimeout(() => {
        hideProfileCardError();
    }, 5000);
}

function hideProfileCardError() {
    profile_card_error.style.display = 'none';
    profile_card_error_text.textContent = '';
}

// User name card click - show profile card
user_name_card?.addEventListener('click', () => {
    showProfileCard();
});

// Close profile card
profile_card_close?.addEventListener('click', () => {
    hideProfileCard();
});

profile_card_cancel?.addEventListener('click', () => {
    hideProfileCard();
});

// Close on overlay click (outside card)
profile_card_overlay?.addEventListener('click', (e) => {
    if (e.target === profile_card_overlay) {
        hideProfileCard();
    }
});

// Close on ESC key
document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape' && profile_card_overlay?.classList.contains('show')) {
        hideProfileCard();
    }
});

async function saveCustomizedDescription() {
    const description = profile_customized_description.value;

    try {
        const response = await fetch(`${window.SERVER_CONFIG.baseUrl}/user/customized_description`, {
            method: 'POST',
            credentials: 'include',
            cache: 'no-store',
            headers: {
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ description }),
        });

        if (!response.ok) {
            if (response.status === 401) {
                handle_auth_error();
                hideProfileCard();
            } else {
                const errorData = await response.json().catch(() => ({ error: 'Failed to save description.' }));
                throw new Error(errorData.error || 'Failed to save description.');
            }
        } else {
            // Success
            hideProfileCard();
            // Refresh user info to get updated description
            const user = await loadUserInfo();
            if (user) {
                updateUserNameCard(user);
            }
        }
    } catch (error) {
        console.error('Failed to save description:', error);
        showProfileCardError(error.message);
    }
}

profile_card_save?.addEventListener('click', () => {
    saveCustomizedDescription();
});

// Profile picture upload functionality
pfp_file_input?.addEventListener('change', async (e) => {
    const file = e.target.files?.[0];
    if (!file) {
        return;
    }

    // Hide any previous errors
    hideProfileCardError();

    // Validate file type
    if (!file.type.startsWith('image/')) {
        showProfileCardError('Invalid File: Please select an image file.');
        pfp_file_input.value = '';
        return;
    }

    // Validate file size (10MB limit)
    const maxSize = 10 * 1024 * 1024; // 10MB
    if (file.size > maxSize) {
        showProfileCardError('File Too Large: Image must be smaller than 10MB.');
        pfp_file_input.value = '';
        return;
    }

    // Show loading state
    const uploadBtn = document.querySelector('.profile-picture-upload-btn');
    const originalText = uploadBtn.textContent;
    uploadBtn.textContent = 'Uploading...';
    uploadBtn.disabled = true;

    try {
        await uploadPfp(file);
        
        // Clear the file input
        pfp_file_input.value = '';
        
        // Refresh profile picture display
        const user = await loadUserInfo();
        if (user) {
            updateProfilePictureDisplay(user, user.id);
            updateUserNameCard(user);
        }
        
        // Refresh profile pictures cache for current user
        const selfId = await initSelfId();
        const newPfpUrl = `${window.SERVER_CONFIG.baseUrl}/pfp/${selfId}?t=${Date.now()}`;
        
        // Update or create profile picture in cache
        if (pfps.has(selfId)) {
            const img = pfps.get(selfId);
            img.src = newPfpUrl;
            pfps_status.set(selfId, 'loading');
            img.onload = () => {
                pfps_status.set(selfId, 'ready');
            };
            img.onerror = () => {
                pfps_status.set(selfId, 'broken');
            };
        } else {
            const img = new Image();
            img.src = newPfpUrl;
            pfps.set(selfId, img);
            pfps_status.set(selfId, 'loading');
            img.onload = () => {
                pfps_status.set(selfId, 'ready');
            };
            img.onerror = () => {
                pfps_status.set(selfId, 'broken');
            };
        }
        
        // Small delay to ensure server has processed the upload
        await new Promise(resolve => setTimeout(resolve, 100));
        
        // Update contact object in contacts_by_id to force refresh
        const selfContact = appState.contacts_by_id.get(selfId);
        const newPfpUrlWithCache = `${window.SERVER_CONFIG.baseUrl}/pfp/${selfId}?t=${Date.now()}`;
        if (selfContact) {
            // Update pfp_url with cache busting
            selfContact.pfp_url = newPfpUrlWithCache;
        } else {
            // Create a contact object for self if it doesn't exist
            appState.contacts_by_id.set(selfId, {
                id: selfId,
                name: user?.nickname || 'You',
                pfp_url: newPfpUrlWithCache
            });
        }
        
        // Refresh contacts list first
        await update_left_panel();
        
        // Force clear and refresh message panel to show updated profile pictures
        // Clear first to remove old cached images
        await update_mid_panel(true);
        // Small delay to ensure DOM is cleared
        await new Promise(resolve => setTimeout(resolve, 50));
        // Then refresh with new images
        await update_mid_panel();
        
        // Show success message (optional)
        console.log('Profile picture updated successfully');
    } catch (err) {
        console.error('Failed to upload profile picture:', err);
        if (err.message && err.message.includes('401')) {
            handle_auth_error();
            hideProfileCard();
        } else {
            showProfileCardError(err.message || 'Upload Failed: Unable to upload profile picture. Please try again.');
        }
    } finally {
        uploadBtn.textContent = originalText;
        uploadBtn.disabled = false;
    }
});

// Initialize sidebar resize
initSidebarResize();

// Set find view to false (chat view only)
appState.setFindView(false);
// Set right panel visible by default
set_right_panel_visibility(true);

// Initialize contacts on load
(async () => {
    try {
        const selfId = await initSelfId();
        setSelfId(selfId);
        update_left_panel();
        render_contact_list();
        const user = await loadUserInfo();
        if (user) updateUserNameCard(user);
    } catch (err) {
        console.error('Initialization failed:', err);
        if (err.message && err.message.includes('401')) {
            handle_auth_error();
        } else {
            handle_connection_error();
        }
    }
})();

// Update message panel periodically for non-bot chats
setInterval(() => {
    if (appState.getSelectedUserId() !== BOT_CONTACT_ID) {
        update_mid_panel();
    }
    set_chat_input_enabled();
}, 500);

// Listen for bot updates and refresh the UI
window.addEventListener('bot-message-update', () => {
    if (appState.getSelectedUserId() === BOT_CONTACT_ID) {
        update_mid_panel();
        set_chat_input_enabled();
    }
});

// Export for backward compatibility
export { pfps, pfps_status, BOT_CONTACT_ID };
