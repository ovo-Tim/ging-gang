import { appState } from '/chat/state/appState.js';
import { PreviewCamera } from '/chat/utils/camera.js';
import { searchNewContacts, getPendingContactIds, addToPending } from '/chat/api/contacts.js';
import { profilePictures as pfps, profilePictureStatus as pfps_status } from '/chat/models/profilePictures.js';
import { Contact } from '/chat/models/Contact.js';
import { show_error } from '/chat/ui/errorHandler.js';

export class ContactParticle {
    /**
     * @param {Contact} contact
     * @param {number[]} position
     */
    constructor(contact, position) {
        this.contact = contact;
        this.position = position;
    }
}

let find_canvas, find_canvas_ctx, tooltip, tooltip_username, tooltip_description, tooltip_pending;
let preview_camera;
let onContactClick = null;
let onContactsUpdate = null;
let clickedContactId = null;

export function initCanvasView(elements, onContactClickCallback, onContactsUpdateCallback) {
    find_canvas = elements.find_canvas;
    tooltip = elements.tooltip;
    tooltip_username = elements.tooltip_username;
    tooltip_description = elements.tooltip_description;
    tooltip_pending = document.querySelector('#tooltip-pending') || tooltip.querySelector('.tooltip-pending');
    onContactClick = onContactClickCallback;
    onContactsUpdate = onContactsUpdateCallback;

    find_canvas_ctx = find_canvas.getContext('2d');
    find_canvas_ctx.fillStyle = '#fff';
    find_canvas_ctx.fillRect(0, 0, find_canvas.width, find_canvas.height);

    preview_camera = new PreviewCamera(-0.3, -0.3, [0, 0]);

    // Set up wheel event for camera zoom
    window.addEventListener('wheel', (e) => {
        preview_camera.scroll(e.deltaY);
    });

    // Set up canvas event listeners
    find_canvas.addEventListener('mousemove', (e) => {
        const rect = find_canvas.getBoundingClientRect();
        appState.setMousePosition(e.clientX - rect.left, e.clientY - rect.top);
        logic_tick();
    });

    find_canvas.addEventListener('mouseleave', () => {
        tooltip.style.display = 'none';
    });

    find_canvas.addEventListener('click', async (e) => {
        if (!appState.getFindView()) return;

        const rect = find_canvas.getBoundingClientRect();
        const clickX = e.clientX - rect.left;
        const clickY = e.clientY - rect.top;

        // Check if a contact was clicked
        const center = [find_canvas.width / 2, find_canvas.height / 2];
        const scale = Math.max(find_canvas.width, find_canvas.height / 9 * 16);
        const rotate = performance.now() * 1e-3 * 0.02;
        const point_size = Math.max(15, 0.02 * scale * Math.exp(preview_camera.scale));

        const currentContacts = appState.getCurrentContactParticles() || [];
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

            if (distance <= point_size) {
                // Track clicked contact for darkening effect
                clickedContactId = contact.id;
                
                const isPending = getPendingContactIds().has(contact.id);
                if (isPending) {
                    // Show warning if clicking on pending contact
                    show_error('Already Pending', `You have already sent a friend request to ${contact.name}. Please wait for them to respond.`);
                    break;
                } else {
                    // Contact was clicked, add to pending
                    try {
                        await addToPending(contact.id);
                        if (onContactsUpdate) {
                            onContactsUpdate();
                        }
                    } catch (error) {
                        console.error('Failed to add contact to pending:', error);
                        if (error.message && error.message.includes('401')) {
                            // Auth error will be handled by the error handler
                            throw error;
                        } else {
                            show_error('Request Failed', error.message || 'Unable to send friend request. Please try again.');
                        }
                    }
                    break;
                }
            }
        }
    });
}

export async function search_new_return_map() {
    // Reset clicked contact when performing a new search
    clickedContactId = null;
    
    const search_weights = appState.getSearchWeights();
    const contacts = await searchNewContacts(search_weights);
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

    const mousePos = appState.getMousePosition();
    const mousex = mousePos.x;
    const mousey = mousePos.y;

    /**
     * @param {number} rawx
     * @param {number} rawy
     * @param {number} dist
     * @param {Contact} contact
     * @param {boolean} float
     * @param {boolean} cross
     * @param {boolean} is_pending
     * @returns {boolean}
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

        // Apply dimming for pending contacts - make them darker
        const opacity = is_pending ? 0.15 : 1.0;
        find_canvas_ctx.save();
        find_canvas_ctx.globalAlpha = opacity;

        // Check if this is the clicked contact
        const is_clicked = contact !== null && contact.id === clickedContactId;

        if (contact !== null && pfps.has(contact.id) && pfps_status.get(contact.id) === `ready`) {
            find_canvas_ctx.save();
            find_canvas_ctx.beginPath();
            find_canvas_ctx.arc(viewx, viewy, point_size, 0, Math.PI * 2);
            find_canvas_ctx.clip();
            find_canvas_ctx.drawImage(pfps.get(contact.id), viewx - point_size, viewy - point_size, point_size * 2, point_size * 2);
            find_canvas_ctx.restore();
            
            // Darken the profile picture if this is the clicked contact
            if (is_clicked) {
                find_canvas_ctx.save();
                find_canvas_ctx.globalAlpha = 0.5; // 50% dark overlay
                find_canvas_ctx.fillStyle = 'rgba(0, 0, 0, 1)';
                find_canvas_ctx.beginPath();
                find_canvas_ctx.arc(viewx, viewy, point_size, 0, Math.PI * 2);
                find_canvas_ctx.fill();
                find_canvas_ctx.restore();
            }
        } else {
            if (float) {
                const grad = find_canvas_ctx.createLinearGradient(viewx - point_size, viewy - point_size, viewx + point_size, viewy + point_size);
                if (is_pending) {
                    // Use darker gray gradient for pending contacts
                    grad.addColorStop(0, `#555555`);
                    grad.addColorStop(1, `#333333`);
                } else {
                    grad.addColorStop(0, `#667eea`);
                    grad.addColorStop(1, `#764ba2`);
                }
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
            
            // Darken the circle if this is the clicked contact
            if (is_clicked) {
                find_canvas_ctx.save();
                find_canvas_ctx.globalAlpha = 0.5; // 50% dark overlay
                find_canvas_ctx.fillStyle = 'rgba(0, 0, 0, 1)';
                find_canvas_ctx.beginPath();
                find_canvas_ctx.arc(viewx, viewy, point_size, 0, Math.PI * 2);
                find_canvas_ctx.fill();
                find_canvas_ctx.restore();
            }
        }
        find_canvas_ctx.restore(); // Restore opacity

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

        return false;
    }

    const pendingIds = getPendingContactIds();
    find_canvas_ctx.fillStyle = `rgb(0, 255, 145)`;
    point_size *= 1.1;
    draw_point(0, 0, 0);
    let cross = null;
    for (let contact of contact_particles.reverse()) {
        const is_pending = pendingIds.has(contact.contact.id);
        // Use darker color for pending contacts
        find_canvas_ctx.fillStyle = is_pending ? `rgb(100, 100, 100)` : `rgb(30, 170, 255)`;
        if (draw_point(contact.position[0], contact.position[1], contact.contact.distance, contact.contact, true, false, is_pending)) {
            cross = contact;
        }
    }
    if (cross !== null) {
        const is_pending = pendingIds.has(cross.contact.id);
        // Use darker color for pending contacts
        find_canvas_ctx.fillStyle = is_pending ? `rgb(120, 120, 120)` : `rgb(80, 200, 255)`;
        draw_point(cross.position[0], cross.position[1], cross.contact.distance, cross.contact, true, true, is_pending);
    }
    contact_particles.reverse();
}

function logic_tick() {
    if (!appState.getFindView()) {
        return;
    }
    const rect = find_canvas.getBoundingClientRect();

    // Need to recalculate positions to check hover
    const center = [find_canvas.width / 2, find_canvas.height / 2];
    const scale = Math.max(find_canvas.width, find_canvas.height / 9 * 16);
    const rotate = performance.now() * 1e-3 * 0.02;
    const point_size = Math.max(15, 0.02 * scale * Math.exp(preview_camera.scale));

    const mousePos = appState.getMousePosition();
    const mousex = mousePos.x;
    const mousey = mousePos.y;

    let hovered_contact = null;

    const currentContacts = appState.getCurrentContactParticles() || [];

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
        const isPending = getPendingContactIds().has(hovered_contact.id);
        tooltip_username.textContent = hovered_contact.name;
        tooltip_description.textContent = hovered_contact.description || 'No description';
        
        if (isPending && tooltip_pending) {
            // Show pending indicator
            tooltip_pending.textContent = '⏳ Friend request pending';
            tooltip_pending.style.display = 'block';
        } else if (tooltip_pending) {
            // Hide pending indicator
            tooltip_pending.style.display = 'none';
        }
        tooltip.style.display = 'block';
        tooltip.style.left = (mousex + 15) + 'px';
        tooltip.style.top = (mousey + 15) + 'px';
    } else {
        tooltip.style.display = 'none';
    }
}

let t = performance.now();
let animationRunning = false;

export function startCanvasAnimation() {
    if (animationRunning) return;
    animationRunning = true;

    function tick() {
        if (appState.getFindView()) {
            const particles = appState.getCurrentContactParticles() || [];
            draw_map(particles);
            preview_camera.tick((performance.now() - t) / 1000);
            t = performance.now();
        }
        if (animationRunning) {
            requestAnimationFrame(tick);
        }
    }

    setInterval(() => logic_tick(), 200);
    requestAnimationFrame(tick);
}

export function stopCanvasAnimation() {
    animationRunning = false;
}
