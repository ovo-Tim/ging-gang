import { Contact, get_contacts, search_new, pfps, pfps_status, add_to_pending, get_pending_contact_ids, get_messages, send_message, self_id, init_self_id, BOT_CONTACT_ID, clearBotHistory } from './sim.js';

const /** @type {HTMLDivElement} */ left_panel = document.querySelector('.left_panel');
const /** @type {HTMLDivElement} */ contact_list = document.querySelector('#contact-list');
const /** @type {HTMLDivElement} */ mid_panel = document.querySelector('.mid_panel');
const /** @type {HTMLDivElement} */ mid_panel_chats = document.querySelector('.mid_panel_chats');
const /** @type {HTMLDivElement} */ right_panel = document.querySelector('.right_panel');
const /** @type {HTMLCanvasElement} */ find_canvas = document.querySelector('#find_canvas');
const /** @type {HTMLDivElement} */ tooltip = document.querySelector('#tooltip');
const /** @type {HTMLDivElement} */ tooltip_username = document.querySelector('#tooltip-username');
const /** @type {HTMLDivElement} */ tooltip_description = document.querySelector('#tooltip-description');
const /** @type {HTMLButtonElement} */ view_toggle_btn = document.querySelector('#view-toggle-btn');
const /** @type {HTMLButtonElement} */ settings_toggle_btn = document.querySelector('#settings-toggle-btn');
const /** @type {HTMLButtonElement} */ friends_tab_btn = document.querySelector('#friends-tab');
const /** @type {HTMLButtonElement} */ pending_tab_btn = document.querySelector('#pending-tab');
const /** @type {HTMLSpanElement} */ detail_name = document.querySelector('#detail-name');
const /** @type {HTMLSpanElement} */ detail_id = document.querySelector('#detail-id');
const /** @type {HTMLSpanElement} */ detail_description = document.querySelector('#detail-description');
const /** @type {HTMLTextAreaElement} */ textarea = document.querySelector('.mid_panel_new_chat_enter');
const /** @type {HTMLDivElement} */ send_btn = document.querySelector('.mid_panel_new_chat_send');
const /** @type {HTMLDivElement} */ mid_panel_new_chat = document.querySelector('.mid_panel_new_chat');
const /** @type {HTMLInputElement} */ contacts_search = document.querySelector('#contacts-search');
const /** @type {HTMLDivElement} */ error_overlay = document.querySelector('#error-overlay');
const /** @type {HTMLHeadingElement} */ error_title = document.querySelector('#error-title');
const /** @type {HTMLParagraphElement} */ error_message = document.querySelector('#error-message');
const /** @type {HTMLButtonElement} */ error_retry = document.querySelector('#error-retry');
const /** @type {HTMLButtonElement} */ error_login = document.querySelector('#error-login');
const /** @type {HTMLDivElement} */ search_settings_panel = document.querySelector('#search-settings-panel');
const /** @type {HTMLInputElement} */ main_weight_slider = document.querySelector('#main-weight');
const /** @type {HTMLInputElement} */ personality_weight_slider = document.querySelector('#personality-weight');
const /** @type {HTMLInputElement} */ hobbies_weight_slider = document.querySelector('#hobbies-weight');
const /** @type {HTMLInputElement} */ profession_weight_slider = document.querySelector('#profession-weight');
const /** @type {HTMLSpanElement} */ main_weight_value = document.querySelector('#main-weight-value');
const /** @type {HTMLSpanElement} */ personality_weight_value = document.querySelector('#personality-weight-value');
const /** @type {HTMLSpanElement} */ hobbies_weight_value = document.querySelector('#hobbies-weight-value');
const /** @type {HTMLSpanElement} */ profession_weight_value = document.querySelector('#profession-weight-value');
const /** @type {HTMLButtonElement} */ apply_weights_btn = document.querySelector('#apply-weights-btn');
const /** @type {HTMLButtonElement} */ reset_weights_btn = document.querySelector('#reset-weights-btn');
const /** @type {HTMLButtonElement} */ logout_btn = document.querySelector('#logout-btn');
const /** @type {HTMLButtonElement} */ clear_bot_history_btn = document.querySelector('#clear-bot-history-btn');

async function UIsend_meesage() {
    if (selected_userId !== null && textarea.value !== ``) {
        textarea.contentEditable = false;
        try {
            if (await send_message(selected_userId, textarea.value)) {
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
                error_retry.style.display = 'inline-block';
                error_login.textContent = 'Dismiss';
            }
        } finally {
            textarea.contentEditable = true;
        }
    }
}

send_btn.addEventListener(`click`, (e) => {
    UIsend_meesage();
});

textarea.addEventListener(`input`, (e) => {
    textarea.style.height = 'auto';
    textarea.style.height = textarea.scrollHeight + 'px';
});
textarea.addEventListener(`keydown`, (e) => {
    if (e.key.toLowerCase() === `enter`) {
        UIsend_meesage();
        e.preventDefault();
    }
});

let mousex = -1, mousey = -1;
let /** @type {number | null} */ selected_userId = null;
addEventListener(`mousemove`, (e) => {
    mousex = e.offsetX;
    mousey = e.offsetY;
});

let is_find_view = true;
let is_right_panel_visible = true;
let is_settings_panel_visible = true;
let active_contacts_view = 'friends';
let search_query = '';
let search_weights = {
    main_weight: 1.0,
    personality_weight: 0.5,
    hobbies_weight: 0.5,
    profession_weight: 0.5
};
/** @type {{friends: Contact[], pending: Contact[]}} */
let contacts_by_status = {
    friends: [],
    pending: []
};
/** @type {Map<number, Contact>} */
let contacts_by_id = new Map();
view_toggle_btn.textContent = `×`;

function apply_right_panel_visibility() {
    if (is_right_panel_visible) {
        right_panel.classList.remove('hide');
        mid_panel.classList.add(`narrow`);
    } else {
        right_panel.classList.add('hide');
        mid_panel.classList.remove(`narrow`);
    }
}

function set_right_panel_visibility(next_state) {
    is_right_panel_visible = next_state;
    apply_right_panel_visibility();
}

function toggle_settings_panel() {
    is_settings_panel_visible = !is_settings_panel_visible;
    if (is_settings_panel_visible) {
        search_settings_panel.classList.remove('collapsed');
    } else {
        search_settings_panel.classList.add('collapsed');
    }
}

function update_view_mode() {
    if (is_find_view) {
        find_canvas.classList.remove('hidden');
        settings_toggle_btn.classList.remove('hidden');
        // Show settings panel by default when entering find view
        if (is_settings_panel_visible) {
            search_settings_panel.classList.remove('collapsed');
        } else {
            search_settings_panel.classList.add('collapsed');
        }
        view_toggle_btn.textContent = `×`;
        tooltip.hidden = false;
    } else {
        find_canvas.classList.add('hidden');
        settings_toggle_btn.classList.add('hidden');
        search_settings_panel.classList.add('collapsed');
        tooltip.hidden = true;
        view_toggle_btn.textContent = `+`;
        apply_right_panel_visibility();
    }
}

view_toggle_btn.addEventListener('click', () => {
    is_find_view = !is_find_view;
    update_view_mode();
});

settings_toggle_btn.addEventListener('click', () => {
    toggle_settings_panel();
});

update_view_mode();

function has_value(value) {
    return !(value === undefined || value === null || value === '');
}

/**
 * @param {HTMLElement} element
 * @param {string} value
 * @param {string} fallback
 */
function update_detail(element, value, fallback) {
    if (has_value(value)) {
        element.textContent = value;
        element.classList.remove('detail-placeholder');
    } else {
        element.textContent = fallback;
        element.classList.add('detail-placeholder');
    }
}

/**
 * @param {Contact} contact
 */
function display_contact_details(contact) {
    update_detail(detail_name, contact.name, 'Unknown contact');
    const id_value = contact.id !== undefined ? String(contact.id) : '';
    update_detail(detail_id, id_value, '—');
    update_detail(detail_description, contact.description, 'No description provided.');
    set_right_panel_visibility(true);
    // Add contact to lookup map
    contacts_by_id.set(contact.id, contact);
    if (contact.id != selected_userId)
        update_mid_panel(true);
    selected_userId = contact.id;
    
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

function render_contact_list() {
    if (!contact_list) {
        return;
    }
    contact_list.innerHTML = '';
    const activeList = contacts_by_status[active_contacts_view] || [];
    friends_tab_btn?.classList.toggle('active', active_contacts_view === 'friends');
    pending_tab_btn?.classList.toggle('active', active_contacts_view === 'pending');
    
    // Filter contacts by search query
    const filteredList = activeList.filter(contact => {
        if (!search_query) return true;
        const query = search_query.toLowerCase();
        return contact.name.toLowerCase().includes(query) || 
               (contact.description && contact.description.toLowerCase().includes(query));
    });
    
    if (filteredList.length === 0) {
        const empty_state = document.createElement('div');
        empty_state.classList.add('contact-empty');
        if (search_query) {
            empty_state.textContent = 'No contacts found';
        } else {
            empty_state.textContent = active_contacts_view === 'pending' ? 'No pending requests' : 'No friends available';
        }
        contact_list.appendChild(empty_state);
        return;
    }
    filteredList.forEach(contact => {
        const contact_element = document.createElement('div');
        contact_element.classList.add('contact');

        const pfp = document.createElement('div');
        pfp.classList.add('contact-pfp');
        // Always use pfp_url (which defaults to /pfp/default if null)
        const pfpUrl = contact.pfp_url || `${SERVER_CONFIG.baseUrl}/pfp/default`;
        const img = document.createElement('img');
        img.src = pfpUrl;
        img.alt = contact.name;
        img.onerror = () => {
            // Fallback to initial if image fails to load
            pfp.innerHTML = '';
            pfp.textContent = contact.name.charAt(0).toUpperCase();
        };
        pfp.appendChild(img);

        const username = document.createElement('div');
        username.classList.add('contact-username');
        username.textContent = contact.name;

        contact_element.appendChild(pfp);
        contact_element.appendChild(username);
        contact_element.addEventListener('click', () => {
            display_contact_details(contact);
            console.log(contact);
        });
        contact_list.appendChild(contact_element);
    });
}

/**
 * @param {'friends' | 'pending'} view
 */
function set_active_contacts_view(view) {
    if (active_contacts_view === view) {
        return;
    }
    active_contacts_view = view;
    render_contact_list();
}

function update_left_panel() {
    get_contacts().then(split => {
        contacts_by_status = split;
        // Update contacts lookup map
        contacts_by_id.clear();
        for (const contact of split.friends) {
            contacts_by_id.set(contact.id, contact);
        }
        for (const contact of split.pending) {
            contacts_by_id.set(contact.id, contact);
        }
        render_contact_list();
    }).catch(error => {
        console.error('Failed to fetch contacts:', error);
        show_error('Connection Error', 'Unable to fetch contacts. Please check your connection and try again.');
    });
}

/**
 * Format elapsed time (e.g., "5secs ago", "2mins ago", "1hr ago")
 * @param {number} timestamp - Unix timestamp in milliseconds
 * @returns {string}
 */
function format_time_elapsed(timestamp) {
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

// Error handling functions
function show_error(title, message) {
    error_title.textContent = title;
    error_message.textContent = message;
    error_overlay.classList.add('show');
}

function hide_error() {
    error_overlay.classList.remove('show');
}

function handle_auth_error() {
    show_error('Authentication Required', 'Your session has expired or you are not logged in. Please log in again.');
    error_retry.style.display = 'none';
    error_login.textContent = 'Go to Login';
}

function handle_connection_error() {
    show_error('Connection Error', 'Unable to connect to the server. Please check your connection and try again.');
    error_retry.style.display = 'inline-block';
    error_login.textContent = 'Cancel';
}

// Error overlay event handlers
error_retry.addEventListener('click', () => {
    hide_error();
    window.location.reload();
});

error_login.addEventListener('click', () => {
    hide_error();
    window.location.href = '/login/';
});

// Logout functionality
logout_btn?.addEventListener('click', async () => {
    try {
        const response = await fetch(`${SERVER_CONFIG.baseUrl}/logout`, {
            method: 'POST',
            credentials: 'include',
            cache: 'no-store'
        });
        // Redirect to login page regardless of response status
        // (even if logout fails, we should still redirect)
        window.location.href = '/login/';
    } catch (error) {
        console.error('Logout error:', error);
        // Still redirect to login page even if request fails
        window.location.href = '/login/';
    }
});

// Clear bot history functionality
clear_bot_history_btn?.addEventListener('click', async () => {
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

// Search functionality
contacts_search.addEventListener('input', (e) => {
    search_query = e.target.value;
    render_contact_list();
});

// Weight sliders
function update_weight_display() {
    main_weight_value.textContent = main_weight_slider.value;
    personality_weight_value.textContent = personality_weight_slider.value;
    hobbies_weight_value.textContent = hobbies_weight_slider.value;
    profession_weight_value.textContent = profession_weight_slider.value;
}

main_weight_slider.addEventListener('input', update_weight_display);
personality_weight_slider.addEventListener('input', update_weight_display);
hobbies_weight_slider.addEventListener('input', update_weight_display);
profession_weight_slider.addEventListener('input', update_weight_display);

// Apply weights and refresh search
apply_weights_btn.addEventListener('click', async () => {
    search_weights.main_weight = parseFloat(main_weight_slider.value);
    search_weights.personality_weight = parseFloat(personality_weight_slider.value);
    search_weights.hobbies_weight = parseFloat(hobbies_weight_slider.value);
    search_weights.profession_weight = parseFloat(profession_weight_slider.value);
    
    // Disable button while loading
    apply_weights_btn.disabled = true;
    apply_weights_btn.textContent = 'Searching...';
    
    try {
        // Refresh the search with new weights
        const contacts = await search_new_return_map();
        contacts.sort((a, b) => a.contact.distance - b.contact.distance);
        window.currentContactParticles = contacts;
    } catch (error) {
        console.error('Failed to refresh search:', error);
        show_error('Search Failed', 'Unable to search with new weights. Please try again.');
    } finally {
        apply_weights_btn.disabled = false;
        apply_weights_btn.textContent = 'Apply & Search';
    }
});

// Reset weights to defaults
reset_weights_btn.addEventListener('click', () => {
    main_weight_slider.value = '1.0';
    personality_weight_slider.value = '0.5';
    hobbies_weight_slider.value = '0.5';
    profession_weight_slider.value = '0.5';
    update_weight_display();
});

// Initialize contacts on load
(async () => {
    try {
        await init_self_id();
        update_left_panel();
        render_contact_list();
    } catch (err) {
        console.error('Initialization failed:', err);
        if (err.message && err.message.includes('401')) {
            handle_auth_error();
        } else {
            handle_connection_error();
        }
    }
})();

friends_tab_btn?.addEventListener('click', () => set_active_contacts_view('friends'));
pending_tab_btn?.addEventListener('click', () => set_active_contacts_view('pending'));

// Update contacts periodically
// setInterval(() => update_left_panel(), 1000);

class ContactParticle {
    /**
     * @param {Contact} contact
     * @param {number[]} position
     */
    constructor(contact, position) {
        this.contact = contact;
        this.position = position;
    }
}

async function search_new_return_map() {
    const contacts = await search_new(search_weights);
    console.log('[search_new_return_map] Received contacts:', contacts.length, contacts.map(c => ({ id: c.id, name: c.name, distance: c.distance })));

    if (contacts.length === 0) {
        console.warn('[search_new_return_map] No contacts received, returning empty array');
        return [];
    }

    const distances = contacts.map(contact => contact.distance).filter(d => isFinite(d) && d >= 0);
    // Scale factor to spread out contacts visually (larger = more spread)
    // Keep these small because coordinates get multiplied by canvas scale (~1000-2000)
    const DISTANCE_SCALE = 0.5;
    const MIN_DISTANCE = 0.15; // Minimum distance for contacts (even if distance is 0)
    const MAX_DISTANCE = 0.8; // Maximum distance cap to keep contacts visible

    if (distances.length === 0) {
        console.warn('[search_new_return_map] No valid distances found, using default distance');
        contacts.forEach(contact => {
            contact.distance = MIN_DISTANCE * DISTANCE_SCALE;
        });
    } else {
        let max_disk = Math.max(...distances);
        console.log('[search_new_return_map] Max distance:', max_disk);
        if (!isFinite(max_disk) || max_disk <= 0) {
            console.warn('[search_new_return_map] Invalid max_disk, using default:', max_disk);
            max_disk = 1;
        }
        contacts.forEach(contact => {
            if (isFinite(contact.distance) && contact.distance >= 0) {
                // Normalize to 0-1 range
                let normalized = contact.distance / max_disk;
                // Use square root to spread out small differences more
                // This makes 0.01 vs 0.0 more visually distinct
                let spreadDist = Math.sqrt(normalized);
                // Scale and add minimum distance to avoid clustering at center
                let finalDist = MIN_DISTANCE + (spreadDist * (MAX_DISTANCE - MIN_DISTANCE));
                // Cap at MAX_DISTANCE to ensure contacts stay visible
                contact.distance = Math.min(finalDist, MAX_DISTANCE);
            } else {
                console.warn('[search_new_return_map] Invalid distance for contact:', contact.id, contact.distance);
                contact.distance = MIN_DISTANCE;
            }
        });
    }

    // let mul = (Date.now() + 142857) * 2.85714 % (Math.PI * 2);
    let times = 1 + Date.now() % 100;
    let mul = (Math.sqrt(5) - 1) / 2;
    mul = (mul * times) % (Math.PI * 2);
    const particles = contacts.map(contact => {
        const position = contact.get_random_generated_position(mul);
        if (!isFinite(position[0]) || !isFinite(position[1])) {
            console.error('[search_new_return_map] Invalid position generated for contact:', contact.id, position);
            return new ContactParticle(contact, [0, 0]);
        }
        return new ContactParticle(contact, position);
    });
    console.log('[search_new_return_map] Created particles:', particles.length);
    return particles;
}


// Initialize find canvas
const find_canvas_ctx = find_canvas.getContext('2d');
find_canvas_ctx.fillStyle = '#fff';
find_canvas_ctx.fillRect(0, 0, find_canvas.width, find_canvas.height);

const preview_camera = (() => {
    const SCALE_ADJUST_SPEED = 5.5;
    const SCROLL_SPEED = 0.001;
    class Preview {
        /**
         * @param {number} init_scale
         * @param {number} init_target_scale
         * @param {number[]} init_pos
         */
        constructor(init_scale, init_target_scale, init_pos) {
            this.scale = init_scale;
            this.target = init_target_scale;
            this.pos = init_pos;
        }
        /**
         * @param {number} diff
         */
        scroll(diff) {
            this.target += diff * SCROLL_SPEED;
            if (!isFinite(this.target)) {
                console.error('camera.target became non-finite after scroll:', {
                    diff,
                    'old target': this.target - diff * SCROLL_SPEED,
                    'new target': this.target,
                    SCROLL_SPEED
                });
            }
        }
        /**
         * @param {number} dx
         * @param {number} dy
         */
        offset(dx, dy) {
            this.pos[0] += dx * Math.exp(this.scale);
            this.pos[1] += dy * Math.exp(this.scale);
        }
        /**
         * @param {number} dt
         */
        tick(dt) {
            const old_scale = this.scale;
            this.scale += (1 - Math.exp(-SCALE_ADJUST_SPEED * dt)) * (this.target - this.scale);
            if (!isFinite(this.scale)) {
                console.error('camera.scale became non-finite after tick:', {
                    dt,
                    'old scale': old_scale,
                    'new scale': this.scale,
                    'target': this.target,
                    'SCALE_ADJUST_SPEED': SCALE_ADJUST_SPEED,
                    'Math.exp(-SCALE_ADJUST_SPEED * dt)': Math.exp(-SCALE_ADJUST_SPEED * dt)
                });
            }
        }
        /**
         * @param {number} x
         * @param {number} y
         */
        trans(x, y) {
            const exp_scale = Math.exp(this.scale);
            const result = [(x - this.pos[0]) * exp_scale, (y - this.pos[1]) * exp_scale];
            if (!isFinite(result[0]) || !isFinite(result[1])) {
                console.error('trans() returned non-finite values:', {
                    x, y,
                    'this.pos': this.pos,
                    'this.scale': this.scale,
                    'this.target': this.target,
                    'Math.exp(this.scale)': exp_scale,
                    result
                });
            }
            return result;
        }
    }
    let cam = new Preview(0, 0, [0, 0]);
    window.addEventListener(`wheel`, (e) => {
        cam.scroll(e.deltaY);
    });
    return cam;
})();

/**
 * @param {ContactParticle[]} contact_particles
 */
function draw_map(contact_particles) {
    find_canvas.width = window.innerWidth;
    find_canvas.height = window.innerHeight;
    find_canvas_ctx.fillStyle = `rgb(255, 245, 235)`;
    find_canvas_ctx.fillRect(0, 0, find_canvas.width, find_canvas.height);
    const center = [find_canvas.width / 2, find_canvas.height / 2];
    const scale = Math.max(find_canvas.width, find_canvas.height / 9 * 16);
    const rotate = performance.now() * 1e-3 * 0.02;

    const exp_scale = Math.exp(preview_camera.scale);
    const point_size_raw = 0.02 * scale * exp_scale;
    let point_size = Math.max(15, point_size_raw);

    // Log if point_size becomes non-finite
    if (!isFinite(point_size)) {
        console.error('point_size is non-finite:', {
            'preview_camera.scale': preview_camera.scale,
            'preview_camera.target': preview_camera.target,
            'Math.exp(preview_camera.scale)': exp_scale,
            scale,
            'point_size_raw': point_size_raw,
            point_size
        });
    }


    const circle_positions = [];

    /**
     * @param {number} rawx
     * @param {number} rawy
     * @param {number} dist
     * @param {Contact} contact
     * @param {boolean} float
     * @param {boolean} cross
     * @param {boolean} is_pending
     * @returns {{screenX: number, screenY: number, radius: number} | null}
     */
    function draw_point(rawx, rawy, dist, contact = null, float = false, cross = false, is_pending = false) {
        find_canvas_ctx.strokeStyle = `rgb(75, 75, 75)`;
        find_canvas_ctx.lineWidth = point_size * 0.1;
        find_canvas_ctx.lineCap = `round`;

        const new_rotate = dist === 0 ? 0 : rotate / dist;
        const s = Math.sin(new_rotate), c = Math.cos(new_rotate);
        let pointx = rawx * c + rawy * s;
        let pointy = -rawx * s + rawy * c;
        if (float) {
            let dx = Math.sin((pointx * 0.5 + pointy) * 10);
            let dy = Math.cos((pointx - pointy * 0.7) * 10);
            let dl = Math.sqrt(pointx ** 2 + pointy ** 2);
            pointx += dx * 0.1 * dl;
            pointy += dy * 0.1 * dl;
        }
        [pointx, pointy] = preview_camera.trans(pointx, pointy);
        let viewx = pointx * scale + center[0];
        let viewy = pointy * scale + center[1];

        // Log values when creating gradient to find root cause
        if (float && (!isFinite(viewx) || !isFinite(viewy) || !isFinite(point_size))) {
            console.error('Non-finite values detected in draw_point:', {
                rawx, rawy, dist,
                pointx, pointy,
                'preview_camera.scale': preview_camera.scale,
                'preview_camera.target': preview_camera.target,
                'preview_camera.pos': preview_camera.pos,
                'Math.exp(preview_camera.scale)': Math.exp(preview_camera.scale),
                scale, center,
                viewx, viewy, point_size,
                'point_size calculation': `0.02 * ${scale} * ${Math.exp(preview_camera.scale)} = ${0.02 * scale * Math.exp(preview_camera.scale)}`
            });
        }

        // Apply dimming for pending contacts
        const opacity = is_pending ? 0.2 : 1.0;
        find_canvas_ctx.save();
        find_canvas_ctx.globalAlpha = opacity;

        if (contact !== null && pfps.has(contact.id) && pfps_status.get(contact.id) === `ready`) {
            find_canvas_ctx.save();
            find_canvas_ctx.beginPath();
            find_canvas_ctx.arc(viewx, viewy, point_size, 0, Math.PI * 2);
            find_canvas_ctx.clip();
            find_canvas_ctx.drawImage(pfps.get(contact.id), viewx - point_size, viewy - point_size, point_size * 2, point_size * 2);
            find_canvas_ctx.restore();
        } else {
            if (float) {
                const grad = find_canvas_ctx.createLinearGradient(viewx - point_size, viewy - point_size, viewx + point_size, viewy + point_size);
                grad.addColorStop(0, `#667eea`);
                grad.addColorStop(1, `#764ba2`);
                find_canvas_ctx.fillStyle = grad;
            }
            find_canvas_ctx.beginPath();
            find_canvas_ctx.arc(viewx, viewy, point_size, 0, Math.PI * 2);
            find_canvas_ctx.fill();
            if (float) {
                find_canvas_ctx.fillStyle = `#fff`;
                find_canvas_ctx.textAlign = `center`;
                find_canvas_ctx.font = `${Math.trunc(point_size * 1.2)}px sans-serif`;
                const box = find_canvas_ctx.measureText(contact.name[0]);
                find_canvas_ctx.fillText(contact.name[0], viewx, viewy + (box.actualBoundingBoxAscent - box.actualBoundingBoxDescent) / 2);
            }
            // find_canvas_ctx.stroke();
        }
        find_canvas_ctx.restore(); // Restore opacity

        // find_canvas_ctx.strokeStyle = `rgb`

        if ((viewx - mousex) ** 2 + (viewy - mousey) ** 2 < point_size ** 2) {
            if (cross) {
                find_canvas_ctx.strokeStyle = `rgb(255, 255, 255)`;
                find_canvas_ctx.lineWidth = point_size * 0.3;
                find_canvas_ctx.fillStyle = `rgba(0, 0, 0, 0.3)`;
                find_canvas_ctx.fill();
                find_canvas_ctx.beginPath();
                const d = point_size * 0.55;
                find_canvas_ctx.moveTo(viewx - d, viewy);
                find_canvas_ctx.lineTo(viewx + d, viewy);
                find_canvas_ctx.moveTo(viewx, viewy - d);
                find_canvas_ctx.lineTo(viewx, viewy + d);
                find_canvas_ctx.stroke();
            }
            return true;
        }

        // if (contact) {
        //     return { contact, screenX: viewx, screenY: viewy, radius: point_size };
        // }
        return false;
    }

    const pendingIds = get_pending_contact_ids();
    find_canvas_ctx.fillStyle = `rgb(0, 255, 145)`;
    point_size *= 1.1;
    draw_point(0, 0, 0);
    let cross = null;
    for (let contact of contact_particles.reverse()) {
        find_canvas_ctx.fillStyle = `rgb(30, 170, 255)`;
        const is_pending = pendingIds.has(contact.contact.id);
        if (draw_point(contact.position[0], contact.position[1], contact.contact.distance, contact.contact, true, false, is_pending)) {
            cross = contact;
        }
    }
    if (cross !== null) {
        find_canvas_ctx.fillStyle = `rgb(80, 200, 255)`;
        const is_pending = pendingIds.has(cross.contact.id);
        draw_point(cross.position[0], cross.position[1], cross.contact.distance, cross.contact, true, true, is_pending);
    }
    contact_particles.reverse();
}

search_new_return_map().then(contacts => {
    contacts.sort((a, b) => a.contact.distance - b.contact.distance);
    window.currentContactParticles = contacts;

    // Initialize camera with reasonable values (scale should be negative for zoom out)
    preview_camera.scale = -0.3;
    preview_camera.target = -0.3;

    let t = performance.now();
    let hovered_contact = null;

    function tick() {
        if (is_find_view) {
            const circle_positions = draw_map(window.currentContactParticles || contacts);
            preview_camera.tick((performance.now() - t) / 1000);
            t = performance.now();
        }
        requestAnimationFrame(tick);
    }
    function logic_tick() {
        if (!is_find_view) {
            return;
        }
        const rect = find_canvas.getBoundingClientRect();
        // const mousex = e.clientX - rect.left;
        // const mousey = e.clientY - rect.top;

        // Need to recalculate positions to check hover
        const center = [find_canvas.width / 2, find_canvas.height / 2];
        const scale = Math.max(find_canvas.width, find_canvas.height / 9 * 16);
        const rotate = performance.now() * 1e-3 * 0.02;
        const point_size = Math.max(15, 0.02 * scale * Math.exp(preview_camera.scale));

        hovered_contact = null;
        
        const currentContacts = window.currentContactParticles || contacts;

        for (let contact_particle of currentContacts) {
            const contact = contact_particle.contact;
            const dist = contact.distance;
            const new_rotate = dist === 0 ? 0 : rotate / dist;
            const s = Math.sin(new_rotate), c = Math.cos(new_rotate);
            let pointx = contact_particle.position[0] * c + contact_particle.position[1] * s;
            let pointy = -contact_particle.position[0] * s + contact_particle.position[1] * c;
            let rdx = Math.sin((pointx * 0.5 + pointy) * 10);
            let rdy = Math.cos((pointx - pointy * 0.7) * 10);
            let dl = Math.sqrt(pointx ** 2 + pointy ** 2);
            pointx += rdx * 0.1 * dl;
            pointy += rdy * 0.1 * dl;
            [pointx, pointy] = preview_camera.trans(pointx, pointy);
            let viewx = pointx * scale + center[0];
            let viewy = pointy * scale + center[1];

            const dx = mousex - viewx;
            const dy = mousey - viewy;
            const distance = Math.sqrt(dx * dx + dy * dy);

            if (distance <= point_size) {
                hovered_contact = contact;
                break;
            }
        }

        if (hovered_contact) {
            tooltip_username.textContent = hovered_contact.name;
            tooltip_description.textContent = hovered_contact.description || 'No description';
            tooltip.style.display = 'block';
            tooltip.style.left = (mousex + 15) + 'px';
            tooltip.style.top = (mousey + 15) + 'px';
        } else {
            tooltip.style.display = 'none';
        }
    }

    find_canvas.addEventListener('mousemove', (e) => {
        logic_tick();
    });

    find_canvas.addEventListener('mouseleave', () => {
        tooltip.style.display = 'none';
        hovered_contact = null;
    });

    find_canvas.addEventListener('click', async (e) => {
        if (!is_find_view) return;

        const rect = find_canvas.getBoundingClientRect();
        const clickX = e.clientX - rect.left;
        const clickY = e.clientY - rect.top;

        // Check if a contact was clicked
        const center = [find_canvas.width / 2, find_canvas.height / 2];
        const scale = Math.max(find_canvas.width, find_canvas.height / 9 * 16);
        const rotate = performance.now() * 1e-3 * 0.02;
        const point_size = Math.max(15, 0.02 * scale * Math.exp(preview_camera.scale));

        const currentContacts = window.currentContactParticles || contacts;
        for (let contact_particle of currentContacts) {
            const contact = contact_particle.contact;
            const dist = contact.distance;
            const new_rotate = dist === 0 ? 0 : rotate / dist;
            const s = Math.sin(new_rotate), c = Math.cos(new_rotate);
            let pointx = contact_particle.position[0] * c + contact_particle.position[1] * s;
            let pointy = -contact_particle.position[0] * s + contact_particle.position[1] * c;
            let rdx = Math.sin((pointx * 0.5 + pointy) * 10);
            let rdy = Math.cos((pointx - pointy * 0.7) * 10);
            let dl = Math.sqrt(pointx ** 2 + pointy ** 2);
            pointx += rdx * 0.1 * dl;
            pointy += rdy * 0.1 * dl;
            [pointx, pointy] = preview_camera.trans(pointx, pointy);
            let viewx = pointx * scale + center[0];
            let viewy = pointy * scale + center[1];

            const dx = clickX - viewx;
            const dy = clickY - viewy;
            const distance = Math.sqrt(dx * dx + dy * dy);

            if (distance <= point_size && !get_pending_contact_ids().has(contact.id)) {
                // Contact was clicked, add to pending
                try {
                    await add_to_pending(contact.id);
                    update_left_panel(); // Refresh contacts
                } catch (error) {
                    console.error('Failed to add contact to pending:', error);
                }
                break;
            }
        }
    });

    setInterval(() => logic_tick(), 0.2);
    requestAnimationFrame(tick);
});

/**
 * @param {boolean} [clear_only=false]
 */
async function update_mid_panel(clear_only = false) {
    if (clear_only) {
        mid_panel_chats.innerHTML = ``;
        return;
    }
    if (selected_userId === null)
        return;
    let bottom = scroll_at_bottom();
    console.log(`get meesages`);
    let data;
    try {
        data = await get_messages(selected_userId);
    } catch (err) {
        console.error('Failed to get messages:', err);
        if (err.message && err.message.includes('401')) {
            handle_auth_error();
        }
        return;
    }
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

function scroll_to_bottom() {
    mid_panel_chats.scroll(0, mid_panel_chats.scrollHeight - mid_panel_chats.clientHeight);
}
function scroll_at_bottom() {
    return mid_panel_chats.scrollTop > mid_panel_chats.scrollHeight - mid_panel_chats.clientHeight - 100;
}

setInterval(() => update_mid_panel(), 500);