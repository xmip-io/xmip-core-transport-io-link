# xmip-core-transport-io-link

IO-Link transport: IEC 61131-9 over a serial line, the master's side of one port to one sensor or actuator. It speaks M-sequences of type 0, 1 and 2, the indexed service data unit (ISDU) that reads and writes a parameter, and the process data cycle. One Stream is one parameter, an index and a subindex, carried as one ISDU of at most 232 bytes. A Receive Location reads its parameter each poll; a Send Location writes it. The address names the serial port the master's port drives. A technology of [xmip-core-transport](https://github.com/xmip-io/xmip-core-transport).

An arrival's origin is `iolink://<port>/0x0100/0`, and it carries the port as the IO-Link port the identity gates read. A Send Location writes the parameter its `index` and `subindex` settings name: it sends to the empty target (`Configured::own_target`, `transport::destination::OWN`), read through `transport::destination::named`. A target naming another still wins, `0x0300/1` or `iolink://<port>/0x0300/1`, read by `net::Target` in [xmip-core-library-net](https://github.com/xmip-io/xmip-core-library-net) (ADR-0064, amendment 2026-11-10).

Every M-sequence is written and its answer read through the one port its
address names, which `xmip-core-transport-serial` keeps open between the two,
so a device's answer that comes before the read is read.

Every IO-Link Location on a node naming one port goes through that port's
one handle (ADR-0064, amendment 2026-11-15): the master takes it from what
the node's Locations share (`Configured::shared_by`), so a Send and a Receive
Location on one device both reach it. The port is held for an M-sequence
whole, and for an ISDU transfer whole (`serial::Exchange`), as another
Location's M-sequence inside one would reach the device as part of it.

A device at the far end of a real line reads each master message by the length its first two bytes tell, the control's read bit and the type, where no process data out rides (`MasterMessage::measure`), and says when it holds no ISDU in hand, between two transfers (`Device::idle`). The root's service test stands one so on a pseudo-terminal, and a node's IO-Link Send Location writes a Stream to it.

## Acknowledgement

A receive is an ISDU read of the parameter, which consumes nothing at the
device. Its verdict therefore has nothing to tell the device, whichever it is:
a receive cycle that did not complete loses nothing, and the next read finds
the parameter again. The parameter's bytes arrive whole.

## Security

- **The wire.** The host's, both sides: the serial line the device is wired to. IEC 61131-9 defines no protection.
- **What it presents.** Nothing. A Location naming a secret is refused as its node starts.
- **Not spoken yet.** Nothing: its standard defines none (open problem 278).

## The declaration

`src/declaration.rs` declares the settings and the scheme `iolink`, which `Configured` reads; the crate builds with its `declaration` feature alone, as the capability's guide says: [The declaration](https://github.com/xmip-io/xmip-core-transport/blob/main/doc/adding-a-transport.md#the-declaration).

| setting | side | default | what it sets |
| --- | --- | --- | --- |
| `rate` | both | required | the device's rate: com1 4800, com2 38400 or com3 230400 baud |
| `index` | both | 0x0100 | the index of the parameter a Stream is |
| `subindex` | both | 0 | the subindex of that parameter |
| `timeout` | both | 1 s | the wait on a device that stays busy |

The declaration also holds `STREAM_PARAMETER`, the first vendor-specific index the defaults name, and `DEFAULT_TIMEOUT`; the code reads both from there. It is the same on every operating system, one with no serial port included. The serial technology, whole and its port with it, is behind the default feature.

## Verification

The included workflow is manual-only and calls the versioned shared workflow at
`xmip-io/.github@v1`.
