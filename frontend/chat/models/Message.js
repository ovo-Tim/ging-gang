/**
 * Message model representing a chat message
 */
export class Message {
    /**
     * @param {{
     *  message_id: number,
     *  date: number,
     *  data: string,
     *  user_id: number,
     *  message_type?: 'text' | 'image',
     * }} options
     */
    constructor(options) {
        this.message_id = options.message_id || 0;
        this.date = options.date || ``;
        this.data = options.data || ``;
        this.user_id = options.user_id || 0;
        this.message_type = options.message_type || 'text';
    }
}
