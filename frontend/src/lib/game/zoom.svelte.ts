/** Squares smaller than this are hard to hit with a finger. In pixels. */
const COMFORTABLE = 48;
/** Squares and the frame across the board. */
const ACROSS = 16.5;
/** A tile held this close to the edge of the enlarged board moves the board. */
const EDGE = 34;
const DURATION = 320;

/** Enlarges the board on a phone, where whole it is too small to be touched precisely. */
export class BoardZoom {
	zoomed = $state(false);
	#window: HTMLElement | undefined;
	/** Takes up the full size at once, so that the browser lets it be scrolled anywhere. */
	#content: HTMLElement | undefined;
	/** The board in it, which is animated. */
	#board: HTMLElement | undefined;
	#animation: Animation | undefined;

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
		return () => observer.disconnect();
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
