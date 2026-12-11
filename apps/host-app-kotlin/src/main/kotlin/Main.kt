// A Kotlin host on the JVM: the core and both providers linked into one
// library by the host's own crate, `apps/host-app-native`. The app
// implements storage and confirmation. It wraps the wallet provider in Kotlin
// to see every request the core sends to it, and plays a product by sending
// protocol frames.
//
// The product talks to the core only through the product SDK
// (`signRawFrame`, `describeFrame`, ...), the same one the web host app's
// product uses. Built from the protocol's types, its frames are the bytes a
// product sends.

import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.TimeUnit
import java.util.concurrent.locks.ReentrantLock
import kotlin.concurrent.withLock
import kotlin.system.exitProcess
import kotlinx.coroutines.runBlocking
import uniffi.truapi_host_provider_notifier_log.logNotifier
import uniffi.truapi_host_provider_wallet_mock.MockPhone
import uniffi.truapi_host_provider_wallet_mock.PhoneDecision
import uniffi.product_sdk.FrameLeg
import uniffi.product_sdk.accountsSubscribeFrame
import uniffi.product_sdk.accountsUnsubscribeFrame
import uniffi.product_sdk.describeFrame
import uniffi.product_sdk.getAccountsFrame
import uniffi.product_sdk.pushNotificationFrame
import uniffi.product_sdk.signRawFrame
import uniffi.product_sdk.storageReadFrame
import uniffi.product_sdk.storageWriteFrame
import uniffi.truapi.AccountsListener
import uniffi.truapi.FrameSink
import uniffi.truapi.HostRuntime
import uniffi.truapi.HostSignRawException
import uniffi.truapi.HostSignRawRequest
import uniffi.truapi.Notifier
import uniffi.truapi.ProductAccount
import uniffi.truapi.ProductContext
import uniffi.truapi.ProductRuntime
import uniffi.truapi.ProductStorage
import uniffi.truapi.UserConfirmation
import uniffi.truapi.UserConfirmationReview
import uniffi.truapi.Wallet
import uniffi.truapi.WalletException

/** The app's product storage, in memory. */
class MemoryStorage : ProductStorage {
    private val values = ConcurrentHashMap<String, ByteArray>()

    override suspend fun read(key: String): ByteArray? = values[key]

    override suspend fun write(key: String, value: ByteArray) {
        values[key] = value
    }
}

/** Answers each confirmation as `approves` says. */
class ScriptedConfirmation : UserConfirmation {
    @Volatile var approves = true

    override suspend fun confirmUserAction(review: UserConfirmationReview): Boolean {
        if (review is UserConfirmationReview.SignRaw) {
            val message = review.payload.decodeToString()
            println("  [confirmation] ${review.productId} asks to sign \"$message\": ${if (approves) "approved" else "denied"}")
        }
        return approves
    }
}

/** Kotlin code around the wallet provider: it forwards every call, so it sees
 * each request the core sends and how it ends, and it gives the provider its
 * own accounts listener, so it sees each change the provider pushes. */
class TrackingWallet(private val inner: Wallet) : Wallet {
    override suspend fun accounts(): List<ProductAccount> = track("accounts") { inner.accounts() }

    override suspend fun sign(request: HostSignRawRequest): ByteArray =
        track("sign ${request.payload.size} bytes") { inner.sign(request) }

    override fun setAccountsListener(listener: AccountsListener) {
        inner.setAccountsListener(TrackingListener(listener))
    }

    private suspend fun <T> track(request: String, call: suspend () -> T): T {
        println("  [wallet] $request: pending on the phone")
        try {
            return call().also { println("  [wallet] $request: answered") }
        } catch (error: Exception) {
            if (error is HostSignRawException || error is WalletException) {
                println("  [wallet] $request: ${error::class.simpleName}")
            }
            throw error
        }
    }
}

/** Prints each account list the wallet pushes, then passes it to the core. */
class TrackingListener(private val core: AccountsListener) : AccountsListener {
    override fun accountsChanged(accounts: List<ProductAccount>) {
        println("  [wallet] pushed: ${accounts.map { it.name }}")
        core.accountsChanged(accounts)
    }
}

/** The RFC's example: Kotlin code around the log notifier that also shows
 * each notice in a status bar. */
class StatusNotifier(private val inner: Notifier) : Notifier {
    override suspend fun notify(text: String) {
        println("  [status bar] $text")
        inner.notify(text)
    }
}

/** Prints each frame the core sends to the product, and counts them, so the
 * app waits for a frame instead of sleeping. */
class PrintingSink : FrameSink {
    private val lock = ReentrantLock()
    private val arrived = lock.newCondition()
    private var frames = 0
    private var itemCount = 0

    /** How many subscription items the product received. */
    val items: Int get() = lock.withLock { itemCount }

    override fun emitFrame(frame: ByteArray) {
        val received = describeFrame(frame)
        println("  [product] <- ${received.leg} for ${received.requestId}: ${received.outcome}")
        lock.withLock {
            frames += 1
            if (received.leg == FrameLeg.ITEM) itemCount += 1
            arrived.signalAll()
        }
    }

    /** Waits until the product has received [count] frames in all. */
    fun waitForFrames(count: Int) {
        lock.withLock {
            while (frames < count) {
                if (!arrived.await(5, TimeUnit.SECONDS)) check(false, "frame $count arrived")
            }
        }
    }
}

/** Stops the app with a failure unless [holds], so `make kotlin` fails too. */
fun check(holds: Boolean, claim: String) {
    println("[check] ${if (holds) "ok" else "FAILED"}: $claim")
    if (!holds) exitProcess(1)
}

/** Sends a product frame, then waits until the product has received
 * [expecting] frames in all. */
fun send(product: ProductRuntime, sink: PrintingSink, label: String, frame: ByteArray, expecting: Int) {
    println("[product] -> $label")
    product.receiveFrame(frame)
    sink.waitForFrames(expecting)
}

fun main() = runBlocking {
    val phone = MockPhone(200u)
    phone.addAccount("alice")
    val confirmation = ScriptedConfirmation()
    val runtime = HostRuntime(
        MemoryStorage(),
        confirmation,
        TrackingWallet(phone.wallet()),
        StatusNotifier(logNotifier()),
    )
    val sink = PrintingSink()
    val product = runtime.productRuntime(ProductContext("kotlin-product"), sink)
    val alice = phone.wallet().accounts().first().publicKey
    val message = "hello from Kotlin".encodeToByteArray()

    send(product, sink, "account.getAccounts", getAccountsFrame("1"), 1)
    send(product, sink, "signing.signRaw, confirmed", signRawFrame("2", alice, message), 2)
    confirmation.approves = false
    send(product, sink, "signing.signRaw, denied by the user", signRawFrame("3", alice, message), 3)
    confirmation.approves = true
    phone.setDecision(PhoneDecision.DECLINE)
    send(product, sink, "signing.signRaw, declined on the phone", signRawFrame("4", alice, message), 4)
    phone.setDecision(PhoneDecision.APPROVE)
    send(product, sink, "localStorage.write", storageWriteFrame("5", "note", "a note".encodeToByteArray()), 5)
    send(product, sink, "localStorage.read", storageReadFrame("6", "note"), 6)
    send(product, sink, "notifications.pushNotification", pushNotificationFrame("7", "saved"), 7)
    send(product, sink, "account.accountsSubscribe", accountsSubscribeFrame("8"), 8)
    println("[phone] add account bob")
    phone.addAccount("bob")
    sink.waitForFrames(9)
    check(sink.items == 2, "the product received the current list, then the pushed change")
    // No timing: `receiveFrame` serves the stop before it returns, and the
    // core's one executor runs calls in the order they are woken, so an item for
    // carol would reach the sink before the answer to the next call.
    send(product, sink, "stop account.accountsSubscribe", accountsUnsubscribeFrame("8"), 9)
    println("[phone] add account carol, after the product stopped following")
    phone.addAccount("carol")
    send(product, sink, "account.getAccounts, which sees carol", getAccountsFrame("9"), 10)
    check(sink.items == 2, "a stopped subscription receives nothing more")

    println("[host] a runtime with no providers attached")
    val bareSink = PrintingSink()
    val bare = HostRuntime(MemoryStorage(), confirmation, null, null)
        .productRuntime(ProductContext("kotlin-product"), bareSink)
    send(bare, bareSink, "account.getAccounts", getAccountsFrame("1"), 1)
    send(bare, bareSink, "notifications.pushNotification", pushNotificationFrame("2", "saved"), 2)
}
