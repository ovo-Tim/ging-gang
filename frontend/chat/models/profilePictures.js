/**
 * Profile picture management - stores loaded images and their status
 */

const /** @type {Map<number, HTMLImageElement>} */ profilePictures = new Map();
const /** @type {Map<number, 'loading' | 'ready' | 'broken'>} */ profilePictureStatus = new Map();

export { profilePictures, profilePictureStatus };
