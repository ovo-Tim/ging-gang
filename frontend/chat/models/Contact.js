import { profilePictures, profilePictureStatus } from '/chat/models/profilePictures.js';

// Get server config from global variable (set by config.js)
const SERVER_CONFIG = window.SERVER_CONFIG;

/**
 * Contact model representing a user/contact
 */
export class Contact {
    /**
     * @param {{
     * id: number,
     * name: string,
     * distance?: number,
     * description?: string,
     * pfp_url?: string | null
     * }} options
     */
    constructor(options) {
        this.id = options.id;
        this.name = options.name || options.nickname;
        // Use typeof check to allow 0.0 as a valid distance value
        this.distance = (typeof options.distance === 'number') ? options.distance : Infinity;
        this.description = options.description || '';
        // Use user-specific pfp endpoint if pfp_url is null or missing
        if (options.pfp_url === null || options.pfp_url === undefined || options.pfp_url === '') {
            // Get base URL from SERVER_CONFIG if available, otherwise construct it
            let baseUrl = 'http://127.0.0.1:3000'; // default fallback
            if (typeof SERVER_CONFIG !== 'undefined' && SERVER_CONFIG?.baseUrl) {
                baseUrl = SERVER_CONFIG.baseUrl;
            } else if (typeof getHttpBaseUrl === 'function') {
                try {
                    baseUrl = getHttpBaseUrl();
                } catch (e) {
                    // Use default fallback
                }
            }
            this.pfp_url = `${baseUrl}/pfp/${this.id}`;
        } else {
            this.pfp_url = options.pfp_url;
        }
        if (!profilePictures.has(this.id)) {
            let img = new Image();
            img.src = this.pfp_url;
            profilePictures.set(this.id, img);
            profilePictureStatus.set(this.id, 'loading');
            img.onload = () => {
                profilePictureStatus.set(this.id, 'ready');
            };
            img.onerror = () => {
                profilePictureStatus.set(this.id, 'broken');
            };
        }
    }
    /**
     * @param {number} hashMultiplier
     */
    get_random_generated_position(hashMultiplier) {
        let r = 0;
        for (let i = 0; i < this.name.length; ++i)
            r = (r * hashMultiplier + this.name.charCodeAt(i) * 0.6) % (Math.PI * 2);
        for (let i = 0; i < this.description.length; ++i)
            r = (r * hashMultiplier + this.description.charCodeAt(i) * 0.6) % (Math.PI * 2);
        return [this.distance * Math.sin(r), this.distance * Math.cos(r)];
    }
}
