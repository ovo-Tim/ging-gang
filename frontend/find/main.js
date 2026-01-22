// Main entry point for Find Friends page

import { appState } from '../chat/state/appState.js';
import { initSelfId } from '../chat/api/messages.js';
import { setSelfId } from '../chat/api/websocket.js';
import { getContacts } from '../chat/api/contacts.js';
import { initErrorHandler, show_error, handle_auth_error, handle_connection_error } from '../chat/ui/errorHandler.js';
import { initCanvasView, search_new_return_map, startCanvasAnimation } from '../chat/ui/canvasView.js';
import { initSearchSettings, toggle_settings_panel, update_settings_panel_visibility } from '../chat/ui/searchSettings.js';

// DOM element references
const find_canvas = document.querySelector('#find_canvas');
const settings_toggle_btn = document.querySelector('#settings-toggle-btn');
const chat_toggle_btn = document.querySelector('#chat-toggle-btn');

// Initialize error handler
initErrorHandler({
    error_overlay: document.querySelector('#error-overlay'),
    error_title: document.querySelector('#error-title'),
    error_message: document.querySelector('#error-message'),
    error_retry: document.querySelector('#error-retry'),
    error_login: document.querySelector('#error-login'),
    error_close: document.querySelector('#error-close')
});

// Initialize canvas view
initCanvasView({
    find_canvas: find_canvas,
    tooltip: document.querySelector('#tooltip'),
    tooltip_username: document.querySelector('#tooltip-username'),
    tooltip_description: document.querySelector('#tooltip-description'),
    tooltip_pending: document.querySelector('#tooltip-pending')
}, null, () => {
    // Callback to refresh contacts when friend requests are sent
    update_contacts();
});

// Initialize search settings
initSearchSettings({
    search_settings_panel: document.querySelector('#search-settings-panel'),
    main_weight_slider: document.querySelector('#main-weight'),
    personality_weight_slider: document.querySelector('#personality-weight'),
    hobbies_weight_slider: document.querySelector('#hobbies-weight'),
    profession_weight_slider: document.querySelector('#profession-weight'),
    main_weight_value: document.querySelector('#main-weight-value'),
    personality_weight_value: document.querySelector('#personality-weight-value'),
    hobbies_weight_value: document.querySelector('#hobbies-weight-value'),
    profession_weight_value: document.querySelector('#profession-weight-value'),
    apply_weights_btn: document.querySelector('#apply-weights-btn'),
    reset_weights_btn: document.querySelector('#reset-weights-btn')
}, async () => {
    try {
        const contacts = await search_new_return_map();
        contacts.sort((a, b) => a.contact.distance - b.contact.distance);
        appState.setCurrentContactParticles(contacts);
    } catch (error) {
        console.error('Failed to refresh search:', error);
        show_error('Search Failed', 'Unable to search with new weights. Please try again.');
    }
});

// Set find view to true (always on for this page)
appState.setFindView(true);

// Update settings panel visibility
update_settings_panel_visibility();

function update_contacts() {
    getContacts().then(split => {
        appState.setContactsByStatus(split);
    }).catch(error => {
        console.error('Failed to fetch contacts:', error);
        show_error('Connection Error', 'Unable to fetch contacts. Please check your connection and try again.');
    });
}

// Event listeners
settings_toggle_btn.addEventListener('click', () => {
    toggle_settings_panel();
});

chat_toggle_btn.addEventListener('click', () => {
    window.location.href = '/chat/';
});

// Initialize on load
(async () => {
    try {
        const selfId = await initSelfId();
        setSelfId(selfId);
        update_contacts();

        // Initialize canvas with search results
        const contacts = await search_new_return_map();
        contacts.sort((a, b) => a.contact.distance - b.contact.distance);
        appState.setCurrentContactParticles(contacts);
        startCanvasAnimation();
    } catch (err) {
        console.error('Initialization failed:', err);
        if (err.message && err.message.includes('401')) {
            handle_auth_error();
        } else {
            handle_connection_error();
        }
    }
})();
