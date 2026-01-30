import { appState } from '/chat/state/appState.js';
import { SERVER_CONFIG } from '/chat/api/config.js';
import { acceptFriendRequest, denyFriendRequest, getSentPendingContactIds, blockUser, unblockUser } from '/chat/api/contacts.js';
import { show_error, handle_auth_error } from '/chat/ui/errorHandler.js';
import { BOT_CONTACT_ID } from '/chat/api/bot.js';

let contact_list, friends_tab_btn, pending_tab_btn, blocked_tab_btn, contacts_search;
let onContactSelect = null;
let onContactsUpdate = null;

export function initContactList(elements, onSelectCallback, onContactsUpdateCallback = null) {
    contact_list = elements.contact_list;
    friends_tab_btn = elements.friends_tab_btn;
    pending_tab_btn = elements.pending_tab_btn;
    blocked_tab_btn = elements.blocked_tab_btn;
    contacts_search = elements.contacts_search;
    onContactSelect = onSelectCallback;
    onContactsUpdate = onContactsUpdateCallback;

    // Search functionality
    contacts_search.addEventListener('input', (e) => {
        appState.setSearchQuery(e.target.value);
        render_contact_list();
    });

    // Tab buttons
    friends_tab_btn?.addEventListener('click', () => set_active_contacts_view('friends'));
    pending_tab_btn?.addEventListener('click', () => set_active_contacts_view('pending'));
    blocked_tab_btn?.addEventListener('click', () => set_active_contacts_view('blocked'));
}

export function render_contact_list() {
    if (!contact_list) {
        return;
    }
    contact_list.innerHTML = '';
    const contacts_by_status = appState.getContactsByStatus();
    const active_contacts_view = appState.getActiveContactsView();
    const search_query = appState.getSearchQuery();

    let activeList = contacts_by_status[active_contacts_view] || [];
    const sentPendingIds = getSentPendingContactIds();

    // If viewing friends, also include sent pending requests
    if (active_contacts_view === 'friends') {
        const sentPendingContacts = contacts_by_status.sentPending || [];
        activeList = [...activeList, ...sentPendingContacts];
    }

    // If viewing blocked, show both blocked users and users who blocked you
    let blockedByList = [];
    if (active_contacts_view === 'blocked') {
        blockedByList = contacts_by_status.blockedBy || [];
    }

    friends_tab_btn?.classList.toggle('active', active_contacts_view === 'friends');
    pending_tab_btn?.classList.toggle('active', active_contacts_view === 'pending');
    blocked_tab_btn?.classList.toggle('active', active_contacts_view === 'blocked');

    // Filter contacts by search query
    const filteredList = activeList.filter(contact => {
        if (!search_query) return true;
        const query = search_query.toLowerCase();
        return contact.name.toLowerCase().includes(query) ||
            (contact.description && contact.description.toLowerCase().includes(query));
    });

    const filteredBlockedByList = blockedByList.filter(contact => {
        if (!search_query) return true;
        const query = search_query.toLowerCase();
        return contact.name.toLowerCase().includes(query) ||
            (contact.description && contact.description.toLowerCase().includes(query));
    });

    if (filteredList.length === 0 && filteredBlockedByList.length === 0) {
        const empty_state = document.createElement('div');
        empty_state.classList.add('contact-empty');
        if (search_query) {
            empty_state.textContent = 'No contacts found';
        } else {
            if (active_contacts_view === 'pending') {
                empty_state.textContent = 'No pending requests';
            } else if (active_contacts_view === 'blocked') {
                empty_state.textContent = 'No blocked users';
            } else {
                empty_state.textContent = 'No friends available';
            }
        }
        contact_list.appendChild(empty_state);
        return;
    }

    // Add section header for blocked users if in blocked view
    if (active_contacts_view === 'blocked' && filteredList.length > 0) {
        const sectionHeader = document.createElement('div');
        sectionHeader.classList.add('contact-section-header');
        sectionHeader.textContent = 'Users you blocked';
        sectionHeader.style.padding = '10px 15px';
        sectionHeader.style.fontSize = '0.85em';
        sectionHeader.style.color = '#888';
        sectionHeader.style.fontWeight = '600';
        sectionHeader.style.textTransform = 'uppercase';
        contact_list.appendChild(sectionHeader);
    }

    filteredList.forEach(contact => {
        const contact_element = document.createElement('div');
        contact_element.classList.add('contact');

        const pfp = document.createElement('div');
        pfp.classList.add('contact-pfp');
        // Always use pfp_url (which defaults to /pfp/{user_id} if null)
        const pfpUrl = contact.pfp_url || `${SERVER_CONFIG.baseUrl}/pfp/${contact.id}`;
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

        // Check if this is a sent pending request (shown in friends tab)
        const sentPendingIds = getSentPendingContactIds();
        const isSentPending = sentPendingIds.has(contact.id);

        if (isSentPending && active_contacts_view === 'friends') {
            // Show "request sent" text for sent pending requests in friends tab
            const statusText = document.createElement('div');
            statusText.classList.add('contact-status-text');
            statusText.textContent = 'request sent';
            statusText.style.fontSize = '0.8em';
            statusText.style.color = '#888';
            statusText.style.fontStyle = 'italic';
            statusText.style.marginLeft = 'auto';
            contact_element.appendChild(statusText);
        }

        // Add accept/deny/block buttons for pending contacts (received requests)
        if (active_contacts_view === 'pending' && !isSentPending) {
            const actions = document.createElement('div');
            actions.classList.add('contact-actions');

            const acceptBtn = document.createElement('button');
            acceptBtn.classList.add('contact-action-btn', 'contact-accept-btn');
            acceptBtn.textContent = 'Accept';
            acceptBtn.addEventListener('click', async (e) => {
                e.stopPropagation();
                acceptBtn.disabled = true;
                acceptBtn.textContent = '...';
                try {
                    await acceptFriendRequest(contact.id);
                    if (onContactsUpdate) {
                        onContactsUpdate();
                    }
                } catch (error) {
                    console.error('Failed to accept friend request:', error);
                    if (error.message && error.message.includes('401')) {
                        handle_auth_error();
                    } else {
                        show_error('Accept Failed', error.message || 'Unable to accept friend request. Please try again.');
                    }
                    acceptBtn.disabled = false;
                    acceptBtn.textContent = 'Accept';
                }
            });

            const denyBtn = document.createElement('button');
            denyBtn.classList.add('contact-action-btn', 'contact-deny-btn');
            denyBtn.textContent = 'Deny';
            denyBtn.addEventListener('click', async (e) => {
                e.stopPropagation();
                denyBtn.disabled = true;
                denyBtn.textContent = '...';
                try {
                    await denyFriendRequest(contact.id);
                    if (onContactsUpdate) {
                        onContactsUpdate();
                    }
                } catch (error) {
                    console.error('Failed to deny friend request:', error);
                    if (error.message && error.message.includes('401')) {
                        handle_auth_error();
                    } else {
                        show_error('Deny Failed', error.message || 'Unable to deny friend request. Please try again.');
                    }
                    denyBtn.disabled = false;
                    denyBtn.textContent = 'Deny';
                }
            });

            const blockBtn = document.createElement('button');
            blockBtn.classList.add('contact-action-btn', 'contact-block-btn');
            blockBtn.textContent = 'Block';
            blockBtn.addEventListener('click', async (e) => {
                e.stopPropagation();
                blockBtn.disabled = true;
                blockBtn.textContent = '...';
                try {
                    await blockUser(contact.id);
                    if (onContactsUpdate) {
                        onContactsUpdate();
                    }
                } catch (error) {
                    console.error('Failed to block user:', error);
                    if (error.message && error.message.includes('401')) {
                        handle_auth_error();
                    } else {
                        show_error('Block Failed', error.message || 'Unable to block user. Please try again.');
                    }
                    blockBtn.disabled = false;
                    blockBtn.textContent = 'Block';
                }
            });

            actions.appendChild(acceptBtn);
            actions.appendChild(denyBtn);
            actions.appendChild(blockBtn);
            contact_element.appendChild(actions);
        }

        // Add block button for friends (not sent pending, not bot)
        if (active_contacts_view === 'friends' && !isSentPending && contact.id !== BOT_CONTACT_ID) {
            const actions = document.createElement('div');
            actions.classList.add('contact-actions');

            const blockBtn = document.createElement('button');
            blockBtn.classList.add('contact-action-btn', 'contact-block-btn');
            blockBtn.textContent = 'Block';
            blockBtn.addEventListener('click', async (e) => {
                e.stopPropagation();
                if (!confirm(`Are you sure you want to block ${contact.name}?`)) {
                    return;
                }
                blockBtn.disabled = true;
                blockBtn.textContent = '...';
                try {
                    await blockUser(contact.id);
                    if (onContactsUpdate) {
                        onContactsUpdate();
                    }
                } catch (error) {
                    console.error('Failed to block user:', error);
                    if (error.message && error.message.includes('401')) {
                        handle_auth_error();
                    } else {
                        show_error('Block Failed', error.message || 'Unable to block user. Please try again.');
                    }
                    blockBtn.disabled = false;
                    blockBtn.textContent = 'Block';
                }
            });

            actions.appendChild(blockBtn);
            contact_element.appendChild(actions);
        }

        // Display blocked users in blocked tab with unblock button
        if (active_contacts_view === 'blocked') {
            const actions = document.createElement('div');
            actions.classList.add('contact-actions');

            const unblockBtn = document.createElement('button');
            unblockBtn.classList.add('contact-action-btn', 'contact-unblock-btn');
            unblockBtn.textContent = 'Unblock';
            unblockBtn.addEventListener('click', async (e) => {
                e.stopPropagation();
                unblockBtn.disabled = true;
                unblockBtn.textContent = '...';
                try {
                    await unblockUser(contact.id);
                    if (onContactsUpdate) {
                        onContactsUpdate();
                    }
                } catch (error) {
                    console.error('Failed to unblock user:', error);
                    if (error.message && error.message.includes('401')) {
                        handle_auth_error();
                    } else {
                        show_error('Unblock Failed', error.message || 'Unable to unblock user. Please try again.');
                    }
                    unblockBtn.disabled = false;
                    unblockBtn.textContent = 'Unblock';
                }
            });

            actions.appendChild(unblockBtn);
            contact_element.appendChild(actions);
        }

        contact_element.addEventListener('click', () => {
            if (onContactSelect) {
                onContactSelect(contact);
            }
            console.log(contact);
        });
        contact_list.appendChild(contact_element);
    });

    // If in blocked view, also show users who blocked you
    if (active_contacts_view === 'blocked' && filteredBlockedByList.length > 0) {
        // Add section header
        const sectionHeader = document.createElement('div');
        sectionHeader.classList.add('contact-section-header');
        sectionHeader.textContent = 'Users who blocked you';
        sectionHeader.style.padding = '10px 15px';
        sectionHeader.style.fontSize = '0.85em';
        sectionHeader.style.color = '#888';
        sectionHeader.style.fontWeight = '600';
        sectionHeader.style.textTransform = 'uppercase';
        sectionHeader.style.borderTop = '1px solid #333';
        sectionHeader.style.marginTop = '10px';
        contact_list.appendChild(sectionHeader);

        filteredBlockedByList.forEach(contact => {
            const contact_element = document.createElement('div');
            contact_element.classList.add('contact');

            const pfp = document.createElement('div');
            pfp.classList.add('contact-pfp');
            const pfpUrl = contact.pfp_url || `${SERVER_CONFIG.baseUrl}/pfp/${contact.id}`;
            const img = document.createElement('img');
            img.src = pfpUrl;
            img.alt = contact.name;
            img.onerror = () => {
                pfp.innerHTML = '';
                pfp.textContent = contact.name.charAt(0).toUpperCase();
            };
            pfp.appendChild(img);

            const username = document.createElement('div');
            username.classList.add('contact-username');
            username.textContent = contact.name;

            contact_element.appendChild(pfp);
            contact_element.appendChild(username);

            const statusText = document.createElement('div');
            statusText.classList.add('contact-status-text');
            statusText.textContent = 'blocked you';
            statusText.style.fontSize = '0.8em';
            statusText.style.color = '#888';
            statusText.style.fontStyle = 'italic';
            statusText.style.marginLeft = 'auto';
            contact_element.appendChild(statusText);

            contact_element.addEventListener('click', () => {
                if (onContactSelect) {
                    onContactSelect(contact);
                }
                console.log(contact);
            });
            contact_list.appendChild(contact_element);
        });
    }
}

/**
 * @param {'friends' | 'pending'} view
 */
export function set_active_contacts_view(view) {
    if (appState.getActiveContactsView() === view) {
        return;
    }
    appState.setActiveContactsView(view);
    render_contact_list();
}
