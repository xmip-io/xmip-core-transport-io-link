//! Both ends of one port in-process: a master on the serial technology's
//! in-process line and a [`Device`] at its far end, answering every
//! M-sequence as it is written. The far end is the device holding what the
//! master wrote, read back as one ISDU.

use std::sync::{Arc, Mutex};

use context::property::IO_LINK_PORT;
use serial::SerialTransport;
use transport::arrived::next_arrival;
use transport::error::{Result, protocol_error};
use transport::held::Held;
use transport::loopback::{FarEnd, LOOPBACK_TIMEOUT, Loopback};
use transport::{ArrivalIdentity, Configured, Transport};

use crate::IoLinkTransport;
use crate::declaration::STREAM_PARAMETER;
use crate::device::Device;
use crate::isdu::DATA_MAX;

impl IoLinkTransport {
    /// Both ends on the serial technology's in-process line: a master and a
    /// device holding the Stream parameter empty, the loopback timeout on
    /// the master.
    #[must_use]
    pub fn loopback() -> Self {
        let device =
            Device::new(0).with_parameter(STREAM_PARAMETER.0, STREAM_PARAMETER.1, Vec::new());
        Self::new(SerialTransport::loopback())
            .attached(device)
            .timing_out_after(LOOPBACK_TIMEOUT)
    }

    /// The same master with `device` at the far end of its line, answering
    /// every M-sequence as it is written.
    #[must_use]
    pub fn attached(mut self, device: Device) -> Self {
        self.device = Some(Arc::new(Mutex::new(device)));
        self
    }
}

impl Loopback for IoLinkTransport {
    fn arrival_identity(&self) -> ArrivalIdentity {
        ArrivalIdentity::Named(&[IO_LINK_PORT])
    }

    /// A Stream travels as one ISDU, and an ISDU is at most 238 bytes with
    /// its framing.
    fn ceiling(&self) -> Option<usize> {
        Some(DATA_MAX)
    }

    /// The device holding what the master wrote, until it is read back.
    fn far_end(&self) -> Result<Box<dyn FarEnd>> {
        if self.device.is_none() {
            return Err(protocol_error("a port with no device attached in-process"));
        }
        let master = self.clone();
        Ok(Box::new(Held::new(
            self.origin(self.index, self.subindex),
            move || next_arrival(master.receive()?, "nothing came back from the device")?.taken(),
        )))
    }

    fn send_to(&self, address: &str, payload: &[u8]) -> Result<()> {
        self.send(address, payload)
    }

    /// In order on one thread: the device answers as the master writes, so
    /// the write goes first and the read-back finds what it left.
    fn exchanges_in_order(&self) -> bool {
        true
    }
}
