/**
 * Camera class for canvas view manipulation
 */
const SCALE_ADJUST_SPEED = 5.5;
const SCROLL_SPEED = 0.001;

export class PreviewCamera {
    /**
     * @param {number} init_scale
     * @param {number} init_target_scale
     * @param {number[]} init_pos
     */
    constructor(init_scale = 0, init_target_scale = 0, init_pos = [0, 0]) {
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
     * @returns {[number, number]}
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
