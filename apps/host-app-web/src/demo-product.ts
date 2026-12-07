// The demo product: it talks to the host only through `@sketch/product-sdk`,
// whose frames go straight into a product runtime. The core serves them as it
// serves any product's frames; the Swift and Kotlin apps send the same ones.

import type { HostRuntime, ProductRuntime } from "@sketch/host-runtime";
import {
  accountsSubscribeFrame,
  accountsUnsubscribeFrame,
  describeFrame,
  FrameLeg,
} from "@sketch/product-sdk";

/** A frame the core sent to the product, read back as text. */
export interface Frame {
  readonly requestId: string;
  readonly leg: FrameLeg;
  readonly outcome: string;
}

/** One product connected to a host runtime. */
export class DemoProduct {
  readonly #runtime: ProductRuntime;
  readonly #answers = new Map<string, (frame: Frame) => void>();
  readonly #items = new Map<string, (frame: Frame) => void>();
  #nextRequest = 0;

  /**
   * Connects the product `productId` to `host`. `onFrame` sees every frame
   * the core sends it, in order.
   */
  constructor(
    host: HostRuntime,
    productId: string,
    onFrame: (frame: Frame) => void = () => {},
  ) {
    this.#runtime = host.productRuntime(
      { productId },
      { emitFrame: (bytes) => this.#receive(bytes, onFrame) },
    );
  }

  /** Sends the request `build` makes, and resolves with its answer. */
  call(build: (requestId: string) => Uint8Array): Promise<Frame> {
    const requestId = this.#requestId();
    return new Promise((resolve) => {
      this.#answers.set(requestId, resolve);
      this.#runtime.receiveFrame(build(requestId));
    });
  }

  /**
   * Follows the account list: each item goes to `onItem` as well as to
   * `onFrame`. Returns a function that sends the stop.
   */
  followAccounts(onItem: (frame: Frame) => void = () => {}): () => void {
    const requestId = this.#requestId();
    this.#items.set(requestId, onItem);
    this.#runtime.receiveFrame(accountsSubscribeFrame(requestId));
    return () => {
      this.#items.delete(requestId);
      this.#runtime.receiveFrame(accountsUnsubscribeFrame(requestId));
    };
  }

  /** Disconnects: the core drops the calls still in flight. */
  disconnect(): void {
    this.#runtime.uniffiDestroy();
  }

  #requestId(): string {
    this.#nextRequest += 1;
    return `p:${this.#nextRequest}`;
  }

  #receive(bytes: Uint8Array, onFrame: (frame: Frame) => void): void {
    const frame: Frame = describeFrame(bytes);
    onFrame(frame);
    if (frame.leg === FrameLeg.Item) {
      this.#items.get(frame.requestId)?.(frame);
      return;
    }
    this.#items.delete(frame.requestId);
    this.#answers.get(frame.requestId)?.(frame);
    this.#answers.delete(frame.requestId);
  }
}
