/** Squares smaller than this are hard to hit with a finger. In pixels. */
const COMFORTABLE = 48;
/** Squares and the frame across the board. */
const ACROSS = 16.5;
/** A tile held this close to the edge of the enlarged board moves the board. */
const EDGE = 34;
const DURATION = 220;

/** Enlarges the board on a phone, where whole it is too small to be touched precisely. */
export class BoardZoom {
	zoomed = $state(false);
	#window: HTMLElement | undefined;
	#content: HTMLElement | undefined;
	#animation: Animation | undefined;

	/** Connects the zoom with the element that scrolls. The board is its only child. */
	attach = (element: HTMLElement) => {
		this.#window = element;
		this.#content = element.firstElementChild as HTMLElement;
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

	/** Enlarges the board. What is at the given point of the screen stays there. */
	in(x: number, y: number) {
		if (this.zoomed || !this.useful || !this.#window || !this.#content) return;
		const box = this.#content.getBoundingClientRect();
		const scale = this.#scale;
		this.#window.style.aspectRatio = `${box.width} / ${box.height}`;
		this.#window.style.overflow = 'auto'; // now, a class would come after the scrolling below
		this.#content.style.width = `${scale * 100}%`;
		this.zoomed = true;
		this.#window.scrollLeft = (x - box.left) * (scale - 1);
		this.#window.scrollTop = (y - box.top) * (scale - 1);
		this.#animate(box);
	}

	/** Enlarges the board around one of its squares. */
	toSquare(square: number) {
		const box = this.#square(square)?.getBoundingClientRect();
		if (box) this.in(box.x + box.width / 2, box.y + box.height / 2);
	}

	out() {
		if (!this.zoomed || !this.#window || !this.#content) return;
		const box = this.#content.getBoundingClientRect();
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
		const box = this.#square(square)?.getBoundingClientRect();
		if (!this.zoomed || !box || !this.#window) return;
		const view = this.#window.getBoundingClientRect();
		const distance = (from: number, to: number, start: number, end: number) =>
			Math.min(0, from - box.width - start) + Math.max(0, to + box.width - end);
		this.#window.scrollBy({
			left: distance(box.left, box.right, view.left, view.right),
			top: distance(box.top, box.bottom, view.top, view.bottom),
			behavior: 'smooth'
		});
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
		return this.#content?.querySelector(`[data-square="${square}"]`);
	}

	/** Lets the board glide from where it was seen. The older animation never gets to its `done`. */
	#animate(from: DOMRect, done?: () => void) {
		this.#animation?.cancel();
		this.#animation = undefined;
		if (matchMedia('(prefers-reduced-motion: reduce)').matches) return done?.();
		const to = this.#content!.getBoundingClientRect();
		const start = `translate(${from.x - to.x}px, ${from.y - to.y}px) scale(${from.width / to.width})`;
		const animation = this.#content!.animate(
			[
				{ transform: start, transformOrigin: '0 0' },
				{ transform: 'none', transformOrigin: '0 0' }
			],
			{ duration: DURATION, easing: 'cubic-bezier(0.2, 0.8, 0.3, 1)' }
		);
		this.#animation = animation;
		animation.onfinish = () => done?.();
	}
}
