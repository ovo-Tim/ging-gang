import { Contact } from '/chat/models/Contact.js';

/**
 * Centralized application state management
 */
class AppState {
    constructor() {
        // Mouse position
        this.mousex = -1;
        this.mousey = -1;
        
        // Selected contact
        /** @type {number | null} */
        this.selected_userId = null;
        
        // View state
        this.is_find_view = true;
        this.is_right_panel_visible = true;
        this.is_settings_panel_visible = true;
        this.active_contacts_view = 'friends';
        
        // Search state
        this.search_query = '';
        this.search_weights = {
            main_weight: 1.0,
            personality_weight: 0.5,
            hobbies_weight: 0.5,
            profession_weight: 0.5
        };
        
        // Contacts state
        /** @type {{friends: Contact[], pending: Contact[], sentPending: Contact[], blocked: Contact[], blockedBy: Contact[]}} */
        this.contacts_by_status = {
            friends: [],
            pending: [],
            sentPending: [],
            blocked: [],
            blockedBy: []
        };
        /** @type {Map<number, Contact>} */
        this.contacts_by_id = new Map();
        
        // Canvas particles
        /** @type {ContactParticle[] | null} */
        this.currentContactParticles = null;

        // LLM state
        this.isLLMGenerating = false;
    }
    
    setLLMGenerating(isGenerating) {
        this.isLLMGenerating = isGenerating;
    }

    getLLMGenerating() {
        return this.isLLMGenerating;
    }

    
    setMousePosition(x, y) {
        this.mousex = x;
        this.mousey = y;
    }
    
    getMousePosition() {
        return { x: this.mousex, y: this.mousey };
    }
    
    setSelectedUserId(userId) {
        this.selected_userId = userId;
    }
    
    getSelectedUserId() {
        return this.selected_userId;
    }
    
    setFindView(enabled) {
        this.is_find_view = enabled;
    }
    
    getFindView() {
        return this.is_find_view;
    }
    
    setRightPanelVisible(visible) {
        this.is_right_panel_visible = visible;
    }
    
    getRightPanelVisible() {
        return this.is_right_panel_visible;
    }
    
    setSettingsPanelVisible(visible) {
        this.is_settings_panel_visible = visible;
    }
    
    getSettingsPanelVisible() {
        return this.is_settings_panel_visible;
    }
    
    setActiveContactsView(view) {
        this.active_contacts_view = view;
    }
    
    getActiveContactsView() {
        return this.active_contacts_view;
    }
    
    setSearchQuery(query) {
        this.search_query = query;
    }
    
    getSearchQuery() {
        return this.search_query;
    }
    
    setSearchWeights(weights) {
        this.search_weights = { ...this.search_weights, ...weights };
    }
    
    getSearchWeights() {
        return { ...this.search_weights };
    }
    
    setContactsByStatus(contacts) {
        this.contacts_by_status = contacts;
        // Update contacts lookup map
        this.contacts_by_id.clear();
        for (const contact of contacts.friends) {
            this.contacts_by_id.set(contact.id, contact);
        }
        for (const contact of contacts.pending) {
            this.contacts_by_id.set(contact.id, contact);
        }
        if (contacts.sentPending) {
            for (const contact of contacts.sentPending) {
                this.contacts_by_id.set(contact.id, contact);
            }
        }
        if (contacts.blocked) {
            for (const contact of contacts.blocked) {
                this.contacts_by_id.set(contact.id, contact);
            }
        }
        if (contacts.blockedBy) {
            for (const contact of contacts.blockedBy) {
                this.contacts_by_id.set(contact.id, contact);
            }
        }
    }
    
    getContactsByStatus() {
        return this.contacts_by_status;
    }
    
    getContactById(id) {
        return this.contacts_by_id.get(id);
    }
    
    setCurrentContactParticles(particles) {
        this.currentContactParticles = particles;
    }
    
    getCurrentContactParticles() {
        return this.currentContactParticles;
    }
}

// Export singleton instance
export const appState = new AppState();
