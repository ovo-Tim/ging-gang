/**
 * Message model representing a chat message
 */
export class Message {
    /**
     * @param {{
     *  date: number,
     *  data: string,
     *  user_id: number,
     * }} options
     */
    constructor(options) {
        this.date = options.date || ``;
        this.data = options.data || ``;
        this.user_id = options.user_id || 0;
    }
}
