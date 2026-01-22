import { appState } from '../state/appState.js';
import { SERVER_CONFIG } from '../api/config.js';

let contact_list, friends_tab_btn, pending_tab_btn, contacts_search;
let onContactSelect = null;

export function initContactList(elements, onSelectCallback) {
    contact_list = elements.contact_list;
    friends_tab_btn = elements.friends_tab_btn;
    pending_tab_btn = elements.pending_tab_btn;
    contacts_search = elements.contacts_search;
    onContactSelect = onSelectCallback;
    
    // Search functionality
    contacts_search.addEventListener('input', (e) => {
        appState.setSearchQuery(e.target.value);
        render_contact_list();
    });
    
    // Tab buttons
    friends_tab_btn?.addEventListener('click', () => set_active_contacts_view('friends'));
    pending_tab_btn?.addEventListener('click', () => set_active_contacts_view('pending'));
}

export function render_contact_list() {
    if (!contact_list) {
        return;
    }
    contact_list.innerHTML = '';
    const contacts_by_status = appState.getContactsByStatus();
    const active_contacts_view = appState.getActiveContactsView();
    const search_query = appState.getSearchQuery();
    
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
        contact_element.addEventListener('click', () => {
            if (onContactSelect) {
                onContactSelect(contact);
            }
            console.log(contact);
        });
        contact_list.appendChild(contact_element);
    });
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
