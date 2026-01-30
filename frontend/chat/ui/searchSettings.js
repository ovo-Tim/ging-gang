import { appState } from '/chat/state/appState.js';

let search_settings_panel, main_weight_slider, personality_weight_slider, hobbies_weight_slider, profession_weight_slider;
let main_weight_value, personality_weight_value, hobbies_weight_value, profession_weight_value;
let apply_weights_btn, reset_weights_btn;
let onApplyWeights = null;

export function initSearchSettings(elements, onApplyCallback) {
    search_settings_panel = elements.search_settings_panel;
    main_weight_slider = elements.main_weight_slider;
    personality_weight_slider = elements.personality_weight_slider;
    hobbies_weight_slider = elements.hobbies_weight_slider;
    profession_weight_slider = elements.profession_weight_slider;
    main_weight_value = elements.main_weight_value;
    personality_weight_value = elements.personality_weight_value;
    hobbies_weight_value = elements.hobbies_weight_value;
    profession_weight_value = elements.profession_weight_value;
    apply_weights_btn = elements.apply_weights_btn;
    reset_weights_btn = elements.reset_weights_btn;
    onApplyWeights = onApplyCallback;
    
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
        const weights = {
            main_weight: parseFloat(main_weight_slider.value),
            personality_weight: parseFloat(personality_weight_slider.value),
            hobbies_weight: parseFloat(hobbies_weight_slider.value),
            profession_weight: parseFloat(profession_weight_slider.value)
        };
        appState.setSearchWeights(weights);
        
        // Disable button while loading
        apply_weights_btn.disabled = true;
        apply_weights_btn.textContent = 'Searching...';
        
        try {
            if (onApplyWeights) {
                await onApplyWeights();
            }
        } catch (error) {
            console.error('Failed to refresh search:', error);
            throw error; // Let caller handle error display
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
}

export function toggle_settings_panel() {
    const is_visible = appState.getSettingsPanelVisible();
    appState.setSettingsPanelVisible(!is_visible);
    if (!is_visible) {
        search_settings_panel.classList.remove('collapsed');
    } else {
        search_settings_panel.classList.add('collapsed');
    }
}

export function update_settings_panel_visibility() {
    const is_visible = appState.getSettingsPanelVisible();
    if (is_visible) {
        search_settings_panel.classList.remove('collapsed');
    } else {
        search_settings_panel.classList.add('collapsed');
    }
}
