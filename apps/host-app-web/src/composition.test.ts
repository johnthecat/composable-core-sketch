// The demo's compositions end to end: the packages the app imports, each with
// its own WASM module, composed as the app composes them and driven by a
// product through the product SDK's frames. Needs `make packages`.

import { describe, expect, test } from "bun:test";

import { logNotifier } from "@parity/truapi-host-provider-notifier-log";
import {
  MockPhone,
  PhoneDecision,
} from "@parity/truapi-host-provider-wallet-mock";
import { HostRuntime, type Wallet } from "@parity/truapi-host";
import {
  FrameLeg,
  getAccountsFrame,
  pushNotificationFrame,
  signRawFrame,
  storageReadFrame,
  storageWriteFrame,
} from "@sketch/product-sdk";
import {
  memoryStorage,
  pageConfirmation,
  showingNotifier,
} from "./host-extensions.js";
import { DemoProduct, type Frame } from "./demo-product.js";
import { trackRequests, type WalletRequest } from "./tracking-wallet.js";
import { TypeScriptWallet } from "./ts-wallet.js";

/** A confirmation the user always approves. */
const approveAll = pageConfirmation(
  () => "approve",
  async () => true,
);

interface Composition {
  product: DemoProduct;
  /** Every frame the core sent to `product`, in order. */
  frames: Frame[];
  /** Another product served by the same runtime. */
  connect(productId: string): DemoProduct;
  phone: MockPhone;
  typeScriptWallet: TypeScriptWallet;
  alice: Uint8Array;
  /** The requests the tracking wrapper saw, oldest first. */
  requests(): Pick<
    WalletRequest,
    "method" | "status" | "summary" | "outcome"
  >[];
  notices: string[];
}

async function compose(options: {
  wallet: "tracked" | "provider" | "typescript" | "none";
  notifier?: "wrapped" | "provider";
}): Promise<Composition> {
  const phone = new MockPhone(0);
  phone.addAccount("alice");
  let requests: readonly WalletRequest[] = [];
  const typeScriptWallet = new TypeScriptWallet();
  await typeScriptWallet.addAccount("carol");
  const wallets: Record<typeof options.wallet, Wallet | undefined> = {
    tracked: trackRequests(phone.wallet(), (latest) => {
      requests = latest;
    }),
    provider: phone.wallet(),
    typescript: typeScriptWallet,
    none: undefined,
  };
  const notices: string[] = [];
  const runtime = new HostRuntime(
    memoryStorage(),
    approveAll,
    wallets[options.wallet],
    {
      wrapped: showingNotifier(logNotifier(), (text) => notices.push(text)),
      provider: logNotifier(),
      none: undefined,
    }[options.notifier ?? "none"],
  );
  const [alice] = await phone.wallet().accounts();
  const frames: Frame[] = [];
  return {
    product: new DemoProduct(runtime, "test-product", (frame) =>
      frames.push(frame),
    ),
    frames,
    connect: (productId) => new DemoProduct(runtime, productId),
    phone,
    typeScriptWallet,
    alice: alice?.publicKey ?? new Uint8Array(32),
    requests: () =>
      [...requests].reverse().map(({ method, status, summary, outcome }) => ({
        method,
        status,
        summary,
        outcome,
      })),
    notices,
  };
}

const message = new TextEncoder().encode("hi");

const sign = async (composition: Composition, publicKey = composition.alice) =>
  (
    await composition.product.call((requestId) =>
      signRawFrame(requestId, publicKey, message),
    )
  ).outcome;

/** Resolves once `condition` holds, checking after each turn of the event loop. */
async function until(condition: () => boolean): Promise<void> {
  for (let turn = 0; turn < 100 && !condition(); turn++) {
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
  expect(condition()).toBe(true);
}

/** The account names in a frame the SDK read back as text. */
const names = (frame: Frame) =>
  [...frame.outcome.matchAll(/name: "([^"]*)"/g)].map((match) => match[1]);

describe("a product talking to the core through the product SDK's frames", () => {
  test("a confirmed signature: the wrapper sees the account check and the product's message", async () => {
    const composition = await compose({ wallet: "tracked" });

    const outcome = await sign(composition);

    expect(outcome).toStartWith("Ok(HostSignRawResponse");
    expect(composition.requests()).toEqual([
      {
        method: "accounts",
        status: "answered",
        summary: "list accounts",
        outcome: "1 account",
      },
      {
        method: "sign",
        status: "answered",
        // "hi", as the product sent it.
        summary: expect.stringMatching(/^sign 2 bytes with /),
        outcome: expect.stringMatching(/^signature /),
      },
    ]);
  });

  test("a request declined on the phone reaches the product as Rejected", async () => {
    const composition = await compose({ wallet: "tracked" });
    composition.phone.setDecision(PhoneDecision.Decline);

    const outcome = await sign(composition);

    expect(outcome).toBe("Err(Domain(Rejected))");
    expect(composition.requests().at(-1)?.status).toBe("rejected");
  });

  // The core reports a dropped call only by aborting its signal, so the
  // wrapper learns of it there, with no status API in the core.
  test("a request still on the phone when the product disconnects is dropped", async () => {
    const composition = await compose({ wallet: "tracked" });
    composition.phone.setDecision(PhoneDecision.Unreachable);
    void sign(composition);
    await until(() => composition.requests().at(-1)?.method === "sign");

    composition.product.disconnect();
    await until(() => composition.requests().at(-1)?.status !== "pending");

    expect(composition.requests().at(-1)).toEqual({
      method: "sign",
      status: "dropped",
      summary: expect.stringMatching(/^sign 2 bytes with /),
      outcome: "the core dropped the call",
    });
  });

  test("a wallet written in TypeScript serves the core like a provider", async () => {
    const composition = await compose({ wallet: "typescript" });

    const accounts = await composition.product.call(getAccountsFrame);
    const [carol] = await composition.typeScriptWallet.accounts();
    const signed = await sign(composition, carol?.publicKey);

    expect({ names: names(accounts), signed }).toEqual({
      names: ["carol"],
      signed: expect.stringMatching(/^Ok\(HostSignRawResponse/),
    });
  });

  test("a notice passes through the host's wrapper to the log provider", async () => {
    const composition = await compose({ wallet: "none", notifier: "wrapped" });

    const shown = await composition.product.call((requestId) =>
      pushNotificationFrame(requestId, "saved"),
    );
    const empty = await composition.product.call((requestId) =>
      pushNotificationFrame(requestId, " "),
    );

    expect({
      shown: shown.outcome,
      empty: empty.outcome,
      notices: composition.notices,
    }).toEqual({
      shown: "Ok(())",
      empty: expect.stringMatching(/^Err\(Domain\(/),
      notices: ["saved", " "],
    });
  });

  /**
   * Follow the product's account subscription: each list's names, a promise
   * for the next item, and the stop.
   */
  const follow = (composition: Composition) => {
    const lists: string[][] = [];
    let arrived = () => {};
    const stop = composition.product.followAccounts((item) => {
      lists.push(names(item));
      arrived();
    });
    const next = () => new Promise<void>((resolve) => (arrived = resolve));
    return { lists, next, stop };
  };

  // No timing: the core serves the product's frames in order, so the answer to
  // a call made after the stop proves the stop was served; and an item the core
  // sent for the next push would reach the product before the answer to a call
  // made after that push.
  test("a stopped subscription receives nothing more", async () => {
    const composition = await compose({ wallet: "tracked" });
    const { lists, next, stop } = follow(composition);
    await next();

    stop();
    await composition.product.call(getAccountsFrame);
    composition.phone.addAccount("bob");
    await composition.product.call(getAccountsFrame);
    const items = composition.frames.filter(
      (frame) => frame.leg === FrameLeg.Item,
    );

    expect({ lists, items: items.length }).toEqual({
      lists: [["alice"]],
      items: 1,
    });
  });

  // The wallet pushes each change to the listener the tracking wrapper gave it,
  // which records it and passes it to the core's.
  test("an account added on the phone reaches the product's subscription through the tracking wallet", async () => {
    const composition = await compose({ wallet: "tracked" });
    const followed = follow(composition);
    await followed.next();

    const pushed = followed.next();
    composition.phone.addAccount("bob");
    await pushed;

    expect(followed.lists).toEqual([["alice"], ["alice", "bob"]]);
    expect(
      composition
        .requests()
        .filter((request) => request.method === "accountsChanged"),
    ).toEqual([
      {
        method: "accountsChanged",
        status: "pushed",
        summary: "the wallet pushed a change",
        outcome: "2 accounts",
      },
    ]);
  });

  test("an account added to a wallet written in TypeScript reaches the product's subscription", async () => {
    const composition = await compose({ wallet: "typescript" });
    const followed = follow(composition);
    await followed.next();

    const pushed = followed.next();
    await composition.typeScriptWallet.addAccount("erin");
    await pushed;

    expect(followed.lists).toEqual([["carol"], ["carol", "erin"]]);
  });

  test("storage goes through the host's ProductStorage, scoped to the product", async () => {
    const composition = await compose({ wallet: "none" });
    const other = composition.connect("other-product");

    const written = await composition.product.call((requestId) =>
      storageWriteFrame(requestId, "note", new TextEncoder().encode("a note")),
    );
    const own = await composition.product.call((requestId) =>
      storageReadFrame(requestId, "note"),
    );
    const others = await other.call((requestId) =>
      storageReadFrame(requestId, "note"),
    );

    expect({
      written: written.outcome,
      own: own.outcome,
      others: others.outcome,
    }).toEqual({
      written: "Ok(())",
      // "a note", as bytes.
      own: "Ok(HostLocalStorageReadResponse { value: Some([97, 32, 110, 111, 116, 101]) })",
      others: "Ok(HostLocalStorageReadResponse { value: None })",
    });
  });

  // Each package has its own WASM module. Here the core holds objects the
  // provider modules built, and the wallet's module holds the accounts
  // listener the core's module built, with no host code between them.
  test("the providers' own objects, passed straight to the core", async () => {
    const composition = await compose({
      wallet: "provider",
      notifier: "provider",
    });
    const followed = follow(composition);
    await followed.next();

    const signed = await sign(composition);
    const pushed = followed.next();
    composition.phone.addAccount("bob");
    await pushed;
    const notice = await composition.product.call((requestId) =>
      pushNotificationFrame(requestId, "saved"),
    );

    expect({
      signed,
      lists: followed.lists,
      notice: notice.outcome,
    }).toEqual({
      signed: expect.stringMatching(/^Ok\(HostSignRawResponse/),
      lists: [["alice"], ["alice", "bob"]],
      notice: "Ok(())",
    });
  });
});
