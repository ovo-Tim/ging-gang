import { Contact, getContacts, searchNewContacts, pfps, pfps_status, addToPending, getPendingContactIds, getMessages, sendMessage, selfId, initSelfId } from './sim.js';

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
const /** @type {HTMLButtonElement} */ right_panel_toggle_btn = document.querySelector('#right-panel-toggle-btn');
const /** @type {HTMLButtonElement} */ friends_tab_btn = document.querySelector('#friends-tab');
const /** @type {HTMLButtonElement} */ pending_tab_btn = document.querySelector('#pending-tab');
const /** @type {HTMLButtonElement} */ logout_btn = document.querySelector('#logout-btn');
const /** @type {HTMLSpanElement} */ detail_name = document.querySelector('#detail-name');
const /** @type {HTMLSpanElement} */ detail_id = document.querySelector('#detail-id');
const /** @type {HTMLSpanElement} */ detail_description = document.querySelector('#detail-description');
const /** @type {HTMLTextAreaElement} */ textarea = document.querySelector('.mid_panel_new_chat_enter');
const /** @type {HTMLDivElement} */ send_btn = document.querySelector('.mid_panel_new_chat_send');
const /** @type {HTMLDivElement} */ mid_panel_new_chat = document.querySelector('.mid_panel_new_chat');

async function handleSendMessage(){
    const message = textarea.value.trim();
    
    if(selectedUserId === null){
        alert('Please select a contact first');
        return;
    }
    
    if(message === ``){
        return;
    }
    
    textarea.disabled = true;
    send_btn.style.opacity = '0.5';
    send_btn.style.cursor = 'not-allowed';
    
    try {
        if(await sendMessage(selectedUserId, message)){
            textarea.value = ``;
        }
        await updateChatPanel();
        scrollToBottom();
    } catch (error) {
        console.error('Failed to send message:', error);
        alert('Failed to send message: ' + error.message);
    } finally {
        textarea.disabled = false;
        send_btn.style.opacity = '1';
        send_btn.style.cursor = 'pointer';
    }
}

send_btn.addEventListener(`click`, (e) => {
    handleSendMessage();
});

textarea.addEventListener(`input`, (e) => {
    textarea.style.height = 'auto';
    textarea.style.height = textarea.scrollHeight + 'px';
});
textarea.addEventListener(`keydown`, (e) => {
    if(e.key.toLowerCase() === `enter`){
        handleSendMessage();
        e.preventDefault();
    }
});

let mouseX = -1, mouseY = -1;
let /** @type {number | null} */ selectedUserId = null;
addEventListener(`mousemove`, (e) => {
    mouseX = e.offsetX;
    mouseY = e.offsetY;
});

let isSearchView = true;
let isRightPanelVisible = true;
let activeContactView = 'friends';
/** @type {{friends: Contact[], pending: Contact[]}} */
let contactsByStatus = {
    friends: [],
    pending: []
};
/** @type {Map<number, Contact>} */
let contactsById = new Map();
view_toggle_btn.textContent = `×`;

function updateRightPanelToggleLabel(){
    right_panel_toggle_btn.textContent = isRightPanelVisible? `>`: `<`;
}

function applyRightPanelVisibility(){
    if(isRightPanelVisible){
        right_panel.classList.remove('hide');
        mid_panel.classList.add(`narrow`);
    }else{
        right_panel.classList.add('hide');
        mid_panel.classList.remove(`narrow`);
    }
}

function setRightPanelVisibility(nextState){
    isRightPanelVisible = nextState;
    updateRightPanelToggleLabel();
    applyRightPanelVisibility();
}

function updateViewMode(){
    if(isSearchView){
        // left_panel.classList.add('hidden');
        // right_panel.classList.add('hide');
        find_canvas.classList.remove('hidden');
        // view_toggle_btn.textContent = 'Chat';
        view_toggle_btn.textContent = `×`;
        tooltip.hidden = false;
    }else{
        // left_panel.classList.remove('hidden');
        find_canvas.classList.add('hidden');
        tooltip.hidden = true;
        view_toggle_btn.textContent = `+`;
        applyRightPanelVisibility();
        // view_toggle_btn.textContent = 'Find New';
    }
}

view_toggle_btn.addEventListener('click', () => {
    isSearchView = !isSearchView;
    updateViewMode();
});

right_panel_toggle_btn.addEventListener('click', () => {
    setRightPanelVisibility(!isRightPanelVisible);
});

update_view_mode();
update_right_panel_toggle_label();

function hasValue(value){
    return !(value === undefined || value === null || value === '');
}

/**
 * @param {HTMLElement} element 
 * @param {string} value 
 * @param {string} fallback 
 */
function updateDetail(element, value, fallback){
    if(hasValue(value)){
        element.textContent = value;
        element.classList.remove('detail-placeholder');
    }else{
        element.textContent = fallback;
        element.classList.add('detail-placeholder');
    }
}

/**
 * @param {Contact} contact 
 */
function displayContactDetails(contact){
    updateDetail(detail_name, contact.name, 'Unknown contact');
    const id_value = contact.id !== undefined? String(contact.id): '';
    updateDetail(detail_id, id_value, '—');
    updateDetail(detail_description, contact.description, 'No description provided.');
    setRightPanelVisibility(true);
    // Add contact to lookup map
    contactsById.set(contact.id, contact);
    if(contact.id != selectedUserId)
        updateChatPanel(true);
    selectedUserId = contact.id;
}

function renderContactList(){
    if(!contact_list){
        return;
    }
    contact_list.innerHTML = '';
    const activeList = contactsByStatus[activeContactView] || [];
    friends_tab_btn?.classList.toggle('active', activeContactView === 'friends');
    pending_tab_btn?.classList.toggle('active', activeContactView === 'pending');
    if(activeList.length === 0){
        const empty_state = document.createElement('div');
        empty_state.classList.add('contact-empty');
        empty_state.textContent = activeContactView === 'pending'? 'No pending requests': 'No friends available';
        contact_list.appendChild(empty_state);
        return;
    }
    activeList.forEach(contact => {
        const contact_element = document.createElement('div');
        contact_element.classList.add('contact');

        const pfp = document.createElement('div');
        pfp.classList.add('contact-pfp');
        if (contact.pfp_url !== null) {
            const img = document.createElement('img');
            img.src = contact.pfp_url;
            img.alt = contact.name;
            pfp.appendChild(img);
        } else {
            pfp.textContent = contact.name.charAt(0).toUpperCase();
        }

        const username = document.createElement('div');
        username.classList.add('contact-username');
        username.textContent = contact.name;

        contact_element.appendChild(pfp);
        contact_element.appendChild(username);
        contact_element.addEventListener('click', () => {
            displayContactDetails(contact);
        });
        contact_list.appendChild(contact_element);
    });
}

/**
 * @param {'friends' | 'pending'} view 
 */
function setActiveContactView(view){
    if(activeContactView === view){
        return;
    }
    activeContactView = view;
    renderContactList();
}

function updateContactList(){
    getContacts().then(split => {
        contactsByStatus = split;
        // Update contacts lookup map
        contactsById.clear();
        for (const contact of split.friends) {
            contactsById.set(contact.id, contact);
        }
        for (const contact of split.pending) {
            contactsById.set(contact.id, contact);
        }
        renderContactList();
    });
}

/**
 * Format elapsed time (e.g., "5secs ago", "2mins ago", "1hr ago")
 * @param {number} timestamp - Unix timestamp in milliseconds
 * @returns {string}
 */
function formatTimeElapsed(timestamp) {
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

// Initialize contacts on load
(async () => {
    try {
        await initSelfId();
        updateContactList();
        renderContactList();
    } catch (err) {
        console.error('Failed to initialize:', err);
        // Session likely expired or not authenticated
        if (err.message?.includes('401') || err.message?.includes('unauthorized')) {
            alert('Session expired. Please login again.');
            window.location.href = '/login/';
        } else {
            alert('Failed to initialize chat. Please try refreshing the page.');
        }
    }
})();

friends_tab_btn?.addEventListener('click', () => setActiveContactView('friends'));
pending_tab_btn?.addEventListener('click', () => setActiveContactView('pending'));

logout_btn?.addEventListener('click', async () => {
    if (!confirm('Are you sure you want to logout?')) return;
    
    try {
        const response = await fetch(`${SERVER_CONFIG.baseUrl}/logout`, {
            method: 'POST',
            credentials: 'include'
        });
        
        if (response.ok) {
            window.location.href = '/';
        } else {
            alert('Logout failed. Please try again.');
        }
    } catch (error) {
        console.error('Logout error:', error);
        alert('Failed to logout: ' + error.message);
    }
});

// Update contacts periodically
// setInterval(() => updateContactList(), 1000);

class ContactParticle{
    /**
     * @param {Contact} contact 
     * @param {number[]} position 
     */
    constructor(contact, position){
        this.contact = contact;
        this.position = position;
    }
}

async function fetchNewContacts(){
    const contacts = await searchNewContacts();
    let maxDistance = Math.max(...contacts.map(contact => contact.distance));
    console.log(maxDistance);
    contacts.map(contact => {
        contact.distance = contact.distance / maxDistance;
    });
    // let mul = (Date.now() + 142857) * 2.85714 % (Math.PI * 2);
    let times = 1 + Date.now() % 100;
    let hashMultiplier = (Math.sqrt(5) - 1) / 2;
    hashMultiplier = (hashMultiplier * times) % (Math.PI * 2);
    return contacts.map(contact => new ContactParticle(contact, contact.get_random_generated_position(hashMultiplier)));
}


// Initialize find canvas
const find_canvas_ctx = find_canvas.getContext('2d');
find_canvas_ctx.fillStyle = '#fff';
find_canvas_ctx.fillRect(0, 0, find_canvas.width, find_canvas.height);

const camera = (() => {
    const SCALE_ADJUST_SPEED = 5.5;
    const SCROLL_SPEED = 0.001;
    class Preview{
        /**
         * @param {number} init_scale 
         * @param {number} init_target_scale
         * @param {number[]} init_pos 
         */
        constructor(init_scale, init_target_scale, init_pos){
            this.scale = init_scale;
            this.target = init_target_scale;
            this.pos = init_pos;
        }
        /**
         * @param {number} diff 
         */
        scroll(diff){
            this.target += diff * SCROLL_SPEED;
        }
        /**
         * @param {number} dx 
         * @param {number} dy 
         */
        offset(dx, dy){
            this.pos[0] += dx * Math.exp(this.scale);
            this.pos[1] += dy * Math.exp(this.scale);
        }
        /**
         * @param {number} dt 
         */
        tick(dt){
            this.scale += (1 - Math.exp(-SCALE_ADJUST_SPEED * dt)) * (this.target - this.scale);
        }
        /**
         * @param {number} x 
         * @param {number} y 
         */
        trans(x, y){
            return [(x - this.pos[0]) * Math.exp(this.scale), (y - this.pos[1]) * Math.exp(this.scale)];
        }
    }
    let cameraInstance = new Preview(0, 0, [0, 0]);
    window.addEventListener(`wheel`, (e) => {
        cameraInstance.scroll(e.deltaY);
    });
    return cameraInstance;
})();

/**
 * @param {ContactParticle[]} contact_particles 
 */
function draw_map(contact_particles){
    find_canvas.width = window.innerWidth;
    find_canvas.height = window.innerHeight;
    find_canvas_ctx.fillStyle = `rgb(255, 245, 235)`;
    find_canvas_ctx.fillRect(0, 0, find_canvas.width, find_canvas.height);
    const center = [find_canvas.width / 2, find_canvas.height / 2];
    const scale = Math.max(find_canvas.width, find_canvas.height / 9 * 16);
    const rotate = performance.now() * 1e-3 * 0.02;

    let point_size = Math.max(15, 0.02 * scale * Math.exp(camera.scale));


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
    function draw_point(rawx, rawy, dist, contact = null, float = false, cross = false, is_pending = false){
        find_canvas_ctx.strokeStyle = `rgb(75, 75, 75)`;
        find_canvas_ctx.lineWidth = point_size * 0.1;
        find_canvas_ctx.lineCap = `round`;

        const new_rotate = dist === 0? 0: rotate / dist;
        const s = Math.sin(new_rotate), c = Math.cos(new_rotate);
        let pointx = rawx * c + rawy * s;
        let pointy = -rawx * s + rawy * c;
        if(float){
            let dx = Math.sin((pointx * 0.5 + pointy) * 10);
            let dy = Math.cos((pointx - pointy * 0.7) * 10);
            let dl = Math.sqrt(pointx ** 2 + pointy ** 2);
            pointx += dx * 0.1 * dl;
            pointy += dy * 0.1 * dl;
        }
        [pointx, pointy] = camera.trans(pointx, pointy);
        let viewx = pointx * scale + center[0];
        let viewy = pointy * scale + center[1];
        
        // Apply dimming for pending contacts
        const opacity = is_pending ? 0.2 : 1.0;
        find_canvas_ctx.save();
        find_canvas_ctx.globalAlpha = opacity;
        
        if(contact !== null && pfps.has(contact.id) && pfps_status.get(contact.id) === `ready`){
            find_canvas_ctx.save();
            find_canvas_ctx.beginPath();
            find_canvas_ctx.arc(viewx, viewy, point_size, 0, Math.PI * 2);
            find_canvas_ctx.clip();
            find_canvas_ctx.drawImage(pfps.get(contact.id), viewx - point_size, viewy - point_size, point_size * 2, point_size * 2);
            find_canvas_ctx.restore();
        }else{
            if(float){
                const grad = find_canvas_ctx.createLinearGradient(viewx - point_size, viewy - point_size, viewx + point_size, viewy + point_size);
                grad.addColorStop(0, `#667eea`);
                grad.addColorStop(1, `#764ba2`);
                find_canvas_ctx.fillStyle = grad;
            }
            find_canvas_ctx.beginPath();
            find_canvas_ctx.arc(viewx, viewy, point_size, 0, Math.PI * 2);
            find_canvas_ctx.fill();
            if(float){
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

        if((viewx - mouseX) ** 2 + (viewy - mouseY) ** 2 < point_size ** 2){
            if(cross){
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

    const pendingIds = getPendingContactIds();
    find_canvas_ctx.fillStyle = `rgb(0, 255, 145)`;
    point_size *= 1.1;
    draw_point(0, 0, 0);
    let cross = null;
    for(let contact of contact_particles.reverse()){
        find_canvas_ctx.fillStyle = `rgb(30, 170, 255)`;
        const is_pending = pendingIds.has(contact.contact.id);
        if(draw_point(contact.position[0], contact.position[1], contact.contact.distance, contact.contact, true, false, is_pending)){
            cross = contact;
        }
    }
    if(cross !== null){
        find_canvas_ctx.fillStyle = `rgb(80, 200, 255)`;
        const is_pending = pendingIds.has(cross.contact.id);
        draw_point(cross.position[0], cross.position[1], cross.contact.distance, cross.contact, true, true, is_pending);
    }
    contact_particles.reverse();
}

fetchNewContacts().then(contacts => {
    contacts.sort((a, b) => a.contact.distance - b.contact.distance);
    
    camera.scale = 30;
    camera.target = -0.3;

    let t = performance.now();
    let hovered_contact = null;
    
    function tick(){
        if(isSearchView){
            const circle_positions = draw_map(contacts);
            camera.tick((performance.now() - t) / 1000);
            t = performance.now();
        }
        requestAnimationFrame(tick);
    }
    function logic_tick(){
        if(!isSearchView){
            return;
        }
        const rect = find_canvas.getBoundingClientRect();
        // const mouseX = e.clientX - rect.left;
        // const mouseY = e.clientY - rect.top;
        
        // Need to recalculate positions to check hover
        const center = [find_canvas.width / 2, find_canvas.height / 2];
        const scale = Math.max(find_canvas.width, find_canvas.height / 9 * 16);
        const rotate = performance.now() * 1e-3 * 0.02;
        const point_size = Math.max(15, 0.02 * scale * Math.exp(camera.scale));
        
        hovered_contact = null;
        
        for(let contact_particle of contacts){
            const contact = contact_particle.contact;
            const dist = contact.distance;
            const new_rotate = dist === 0? 0: rotate / dist;
            const s = Math.sin(new_rotate), c = Math.cos(new_rotate);
            let pointx = contact_particle.position[0] * c + contact_particle.position[1] * s;
            let pointy = -contact_particle.position[0] * s + contact_particle.position[1] * c;
            let rdx = Math.sin((pointx * 0.5 + pointy) * 10);
            let rdy = Math.cos((pointx - pointy * 0.7) * 10);
            let dl = Math.sqrt(pointx ** 2 + pointy ** 2);
            pointx += rdx * 0.1 * dl;
            pointy += rdy * 0.1 * dl;
            [pointx, pointy] = camera.trans(pointx, pointy);
            let viewx = pointx * scale + center[0];
            let viewy = pointy * scale + center[1];
            
            const dx = mouseX - viewx;
            const dy = mouseY - viewy;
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
            tooltip.style.left = (mouseX + 15) + 'px';
            tooltip.style.top = (mouseY + 15) + 'px';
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
        if (!isSearchView) return;
        
        const rect = find_canvas.getBoundingClientRect();
        const clickX = e.clientX - rect.left;
        const clickY = e.clientY - rect.top;
        
        // Check if a contact was clicked
        const center = [find_canvas.width / 2, find_canvas.height / 2];
        const scale = Math.max(find_canvas.width, find_canvas.height / 9 * 16);
        const rotate = performance.now() * 1e-3 * 0.02;
        const point_size = Math.max(15, 0.02 * scale * Math.exp(camera.scale));
        
        for (let contact_particle of contacts) {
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
            [pointx, pointy] = camera.trans(pointx, pointy);
            let viewx = pointx * scale + center[0];
            let viewy = pointy * scale + center[1];
            
            const dx = clickX - viewx;
            const dy = clickY - viewy;
            const distance = Math.sqrt(dx * dx + dy * dy);
            
            if (distance <= point_size && !getPendingContactIds().has(contact.id)) {
                // Contact was clicked, add to pending
                try {
                    await addToPending(contact.id);
                    updateContactList(); // Refresh contacts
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
 * @param {boolean} [clearOnly=false] 
 */
async function updateChatPanel(clearOnly=false){
    if(clearOnly){
        mid_panel_chats.innerHTML = ``;
        return;
    }
    if(selectedUserId === null)
        return;
    
    let bottom = isScrolledToBottom();
    
    try {
        const data = await getMessages(selectedUserId);
    for(let i = 0; i < data.length; ++i){
        let /** @type {HTMLDivElement} */ node = null;
        const is_from_self = data[i].user_id === selfId;
        const message_user_id = data[i].user_id;
        let contact = contactsById.get(message_user_id);
        if (is_from_self) {
            // For messages from ourselves, show "You"
            contact = contact || { name: 'You', pfp_url: null };
        } else {
            // For messages from the selected contact, use their info
            contact = contact || contactsById.get(selectedUserId) || { name: 'Unknown', pfp_url: null };
        }
        
        if(mid_panel_chats.children.length <= i){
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
        }else{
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
            pfpElement.innerHTML = '';
            if (contact.pfp_url) {
                const img = document.createElement('img');
                img.src = contact.pfp_url;
                img.alt = contact.name;
                pfpElement.appendChild(img);
            } else {
                pfpElement.textContent = contact.name.charAt(0).toUpperCase();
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
            timeElement.textContent = formatTimeElapsed(timestamp);
        }
        
        // Update message text
        const textElement = node.querySelector('.message-text');
        if (textElement) {
            textElement.textContent = data[i].data;
        }
        
        if(mid_panel_chats.children.length <= i){
            mid_panel_chats.appendChild(node);
        }
    }
        for(let i = mid_panel_chats.children.length - 1; i >= data.length; --i)
            mid_panel_chats.removeChild(mid_panel_chats.children[i]);
        if(bottom)
            scrollToBottom();
    } catch (error) {
        console.error('Failed to update messages:', error);
        // Don't show alert repeatedly, just log
    }
}

function scrollToBottom(){
    mid_panel_chats.scroll(0, mid_panel_chats.scrollHeight - mid_panel_chats.clientHeight);
}
function isScrolledToBottom(){
    return mid_panel_chats.scrollTop > mid_panel_chats.scrollHeight - mid_panel_chats.clientHeight - 100;
}

setInterval(() => updateChatPanel(), 500);