/** Squares smaller than this are hard to hit with a finger. In pixels. */
const COMFORTABLE = 48;
/** Squares and the frame across the board. */
const ACROSS = 16.5;
/** A tile held this close to the edge of the enlarged board moves the board. */
const EDGE = 34;
const DURATION = 320;
/** Two fingers can enlarge the board this many times more than a tap does. */
const CLOSER = 1.5;
/** A board left by two fingers only this much bigger than whole becomes whole. */
const ALMOST_WHOLE = 1.15;

type Point = { x: number; y: number };
/** Two fingers on the board. All places are measured from the corner of its window. */
type Pinch = {
	middle: Point;
	distance: number;
	/** Where the board was seen and how many times it was bigger than its window. */
	seen: Point & { scale: number };
	/** The same without the transformation. */
	laid: Point & { scale: number };
	now: Point & { scale: number };
};

/** Enlarges the board on a phone, where whole it is too small to be touched precisely. */
export class BoardZoom {
	zoomed = $state(false);
	/** Two fingers are changing the size, so none of them is moving or choosing a tile. */
	pinching = $state(false);
	/** A tile is being dragged, another finger mustn't change the size. */
	locked = false;
	#pinch: Pinch | undefined;
	/** The player has made the board whole by two fingers. */
	#onwhole: () => void;
	#window: HTMLElement | undefined;
	/** Takes up the full size at once, so that the browser lets it be scrolled anywhere. */
	#content: HTMLElement | undefined;
	/** The board in it, which is animated. */
	#board: HTMLElement | undefined;
	#animation: Animation | undefined;

	constructor(onwhole: () => void) {
		this.#onwhole = onwhole;
	}

	/** Connects the zoom with the element that scrolls. The board is in its only child. */
	attach = (element: HTMLElement) => {
		this.#window = element;
		this.#content = element.firstElementChild as HTMLElement;
		this.#board = this.#content.firstElementChild as HTMLElement;
		// the phone was turned
		let width = element.clientWidth;
		const observer = new ResizeObserver(() => {
			if (element.clientWidth !== width) this.out();
			width = element.clientWidth;
		});
		observer.observe(element);
		// not in the template, where these listeners couldn't stop the browser from scrolling
		const listeners = new AbortController();
		const options = { passive: false, signal: listeners.signal };
		element.addEventListener('touchstart', this.#touchstart, options);
		element.addEventListener('touchmove', this.#touchmove, options);
		element.addEventListener('touchend', this.#touchend, options);
		element.addEventListener('touchcancel', this.#touchend, options);
		return () => {
			observer.disconnect();
			listeners.abort();
		};
	};

	/** Is there anything to gain, and is the player using a finger? */
	get useful(): boolean {
		return this.#scale > 1.3 && matchMedia('(pointer: coarse)').matches;
	}

	get #scale(): number {
		return (COMFORTABLE * ACROSS) / (this.#window?.clientWidth || Infinity);
	}

	/**
	 * Enlarges the board. What is at the given point of the screen stays there, or moves so that it
	 * is at least `margin` pixels from the edges.
	 */
	in(x: number, y: number, margin = 0) {
		if (this.zoomed || !this.useful || !this.#window || !this.#content || !this.#board) return;
		const box = this.#board.getBoundingClientRect();
		const scale = this.#scale;
		this.#window.style.aspectRatio = `${box.width} / ${box.height}`;
		this.#window.style.overflow = 'auto'; // now, a class would come after the scrolling below
		this.#content.style.width = `${scale * 100}%`;
		this.zoomed = true;
		const scroll = (at: number, size: number) =>
			at * scale - Math.min(Math.max(at, margin), size - margin);
		this.#window.scrollLeft = scroll(x - box.left, box.width);
		this.#window.scrollTop = scroll(y - box.top, box.height);
		this.#animate(box);
	}

	/** Enlarges the board around one of its squares. */
	toSquare(square: number) {
		const box = this.#square(square)?.getBoundingClientRect();
		if (box) this.in(box.x + box.width / 2, box.y + box.height / 2, COMFORTABLE * 1.5);
	}

	out() {
		if (!this.zoomed || !this.#window || !this.#content || !this.#board) return;
		const box = this.#board.getBoundingClientRect();
		this.#pinch = undefined;
		this.pinching = false;
		this.#board.style.transform = '';
		this.#window.style.aspectRatio = '';
		// the shrinking board mustn't cover the rest of the page, nor go on scrolling
		this.#window.style.overflow = 'hidden';
		this.#window.scrollTo(0, 0);
		this.#content.style.width = '';
		this.zoomed = false;
		this.#animate(box, () => (this.#window!.style.overflow = ''));
	}

	/** Scrolls so that the square and those next to it can be seen. */
	follow(square: number) {
		const element = this.#square(square);
		if (!this.zoomed || !element || !this.#window) return;
		// not where it is seen now, the board may be just getting bigger
		const { offsetLeft, offsetTop, offsetWidth: size } = element;
		const { scrollLeft, scrollTop, clientWidth, clientHeight } = this.#window;
		const distance = (at: number, from: number, length: number) =>
			Math.min(0, at - size - from) + Math.max(0, at + 2 * size - from - length);
		const left = distance(offsetLeft, scrollLeft, clientWidth);
		const top = distance(offsetTop, scrollTop, clientHeight);
		if (Math.hypot(left, top) > 2) this.#window.scrollBy({ left, top, behavior: 'smooth' });
	}

	/** Moves the board while a tile is held at its edge. Called for every frame. */
	push(x: number, y: number) {
		if (!this.zoomed || !this.#window) return;
		const view = this.#window.getBoundingClientRect();
		// below the board is the rack, the tile may be only on its way there
		if (x < view.left - EDGE || x > view.right + EDGE) return;
		if (y < view.top - EDGE || y > view.bottom) return;
		const speed = (at: number, start: number, end: number) =>
			(Math.min(0, at - start - EDGE) + Math.max(0, at - end + EDGE)) / 5;
		this.#window.scrollLeft += speed(x, view.left, view.right);
		this.#window.scrollTop += speed(y, view.top, view.bottom);
	}

	#touchstart = (event: TouchEvent) => {
		if (event.touches.length !== 2) return this.#touchend(event);
		if (this.locked || !this.#window || !this.#board) return;
		if (event.cancelable) event.preventDefault();
		const view = this.#window.getBoundingClientRect();
		const place = () => {
			const box = this.#board!.getBoundingClientRect();
			return { x: box.x - view.x, y: box.y - view.y, scale: box.width / view.width };
		};
		const seen = place();
		this.#animation?.cancel();
		this.#animation = undefined;
		if (!this.zoomed) this.#window.style.aspectRatio = `${view.width} / ${view.height}`;
		this.#window.style.overflow = 'hidden';
		this.#pinch = { ...this.#fingers(event), seen, laid: place(), now: seen };
		this.zoomed = this.pinching = true;
		this.#show();
	};

	#touchmove = (event: TouchEvent) => {
		const pinch = this.#pinch;
		if (!pinch || event.touches.length !== 2 || !this.#window) return;
		if (event.cancelable) event.preventDefault();
		const { middle, distance } = this.#fingers(event);
		const { clientWidth, clientHeight } = this.#window;
		const { seen } = pinch;
		const most = Math.max(this.#scale, 1.3) * CLOSER;
		const scale = Math.min(Math.max((seen.scale * distance) / pinch.distance, 1), most);
		// what was between the fingers stays there, but the board always fills its window
		const at = (to: number, from: number, start: number, size: number) =>
			Math.min(0, Math.max(size * (1 - scale), to - ((from - start) * scale) / seen.scale));
		pinch.now = {
			x: at(middle.x, pinch.middle.x, seen.x, clientWidth),
			y: at(middle.y, pinch.middle.y, seen.y, clientHeight),
			scale
		};
		this.#show();
	};

	#touchend = (event: TouchEvent) => {
		const pinch = this.#pinch;
		if (!pinch || !this.#window || !this.#content || !this.#board) return;
		if (event.cancelable) event.preventDefault(); // it wasn't a tap
		if (pinch.now.scale < ALMOST_WHOLE) {
			this.out();
			this.#onwhole();
			return;
		}
		// the same picture, but sharp and scrollable
		this.#pinch = undefined;
		this.pinching = false;
		this.#board.style.transform = '';
		this.#content.style.width = `${pinch.now.scale * 100}%`;
		this.#window.style.overflow = 'auto';
		this.#window.scrollLeft = -pinch.now.x;
		this.#window.scrollTop = -pinch.now.y;
	};

	/** Only a transformation, so that the board keeps up with the fingers. */
	#show() {
		const { now, laid } = this.#pinch!;
		const style = this.#board!.style;
		style.transformOrigin = '0 0';
		style.transform = `translate(${now.x - laid.x}px, ${now.y - laid.y}px) scale(${now.scale / laid.scale})`;
	}

	#fingers({ touches }: TouchEvent): { middle: Point; distance: number } {
		const [a, b] = [touches[0]!, touches[1]!];
		const view = this.#window!.getBoundingClientRect();
		return {
			middle: {
				x: (a.clientX + b.clientX) / 2 - view.x,
				y: (a.clientY + b.clientY) / 2 - view.y
			},
			distance: Math.max(1, Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY))
		};
	}

	#square(square: number) {
		return this.#content?.querySelector<HTMLElement>(`[data-square="${square}"]`);
	}

	/** Lets the board glide from where it was seen. The older animation never gets to its `done`. */
	#animate(from: DOMRect, done?: () => void) {
		this.#animation?.cancel();
		this.#animation = undefined;
		if (matchMedia('(prefers-reduced-motion: reduce)').matches) return done?.();
		const to = this.#board!.getBoundingClientRect();
		const start = `translate(${from.x - to.x}px, ${from.y - to.y}px) scale(${from.width / to.width})`;
		const animation = this.#board!.animate(
			[
				{ transform: start, transformOrigin: '0 0' },
				{ transform: 'none', transformOrigin: '0 0' }
			],
			{ duration: DURATION, easing: 'cubic-bezier(0.35, 0, 0.15, 1)' }
		);
		this.#animation = animation;
		animation.onfinish = () => done?.();
	}
}
