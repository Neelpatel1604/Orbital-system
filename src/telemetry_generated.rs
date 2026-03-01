#![allow(unused_imports, dead_code, clippy::all)]

use core::cmp::Ordering;
use core::mem;

extern crate alloc;
extern crate flatbuffers;

pub enum TelemetryPacketOffset {}

#[derive(Copy, Clone, PartialEq)]
pub struct TelemetryPacket<'a> {
    pub _tab: flatbuffers::Table<'a>,
}

impl<'a> flatbuffers::Follow<'a> for TelemetryPacket<'a> {
    type Inner = TelemetryPacket<'a>;
    #[inline]
    unsafe fn follow(buf: &'a [u8], loc: usize) -> Self::Inner {
        Self {
            _tab: unsafe { flatbuffers::Table::new(buf, loc) },
        }
    }
}

impl<'a> TelemetryPacket<'a> {
    pub const VT_BATTERY_VOLTAGE: flatbuffers::VOffsetT = 4;
    pub const VT_CPU_TEMP: flatbuffers::VOffsetT = 6;
    pub const VT_ALTITUDE: flatbuffers::VOffsetT = 8;
    pub const VT_TIMESTAMP: flatbuffers::VOffsetT = 10;
    pub const VT_ASSET_ID: flatbuffers::VOffsetT = 12;

    pub const fn get_fully_qualified_name() -> &'static str {
        "orbital_stream.telemetry.TelemetryPacket"
    }

    #[inline]
    pub unsafe fn init_from_table(table: flatbuffers::Table<'a>) -> Self {
        TelemetryPacket { _tab: table }
    }

    #[allow(unused_mut)]
    pub fn create<
        'bldr: 'args,
        'args: 'mut_bldr,
        'mut_bldr,
        A: flatbuffers::Allocator + 'bldr,
    >(
        _fbb: &'mut_bldr mut flatbuffers::FlatBufferBuilder<'bldr, A>,
        args: &'args TelemetryPacketArgs,
    ) -> flatbuffers::WIPOffset<TelemetryPacket<'bldr>> {
        let mut builder = TelemetryPacketBuilder::new(_fbb);
        builder.add_timestamp(args.timestamp);
        builder.add_altitude(args.altitude);
        builder.add_cpu_temp(args.cpu_temp);
        builder.add_battery_voltage(args.battery_voltage);
        builder.add_asset_id(args.asset_id);
        builder.finish()
    }

    #[inline]
    pub fn battery_voltage(&self) -> f32 {
        unsafe {
            self._tab
                .get::<f32>(Self::VT_BATTERY_VOLTAGE, Some(0.0))
                .unwrap()
        }
    }

    #[inline]
    pub fn cpu_temp(&self) -> f32 {
        unsafe {
            self._tab
                .get::<f32>(Self::VT_CPU_TEMP, Some(0.0))
                .unwrap()
        }
    }

    #[inline]
    pub fn altitude(&self) -> f32 {
        unsafe {
            self._tab
                .get::<f32>(Self::VT_ALTITUDE, Some(0.0))
                .unwrap()
        }
    }

    #[inline]
    pub fn timestamp(&self) -> u64 {
        unsafe {
            self._tab
                .get::<u64>(Self::VT_TIMESTAMP, Some(0))
                .unwrap()
        }
    }

    #[inline]
    pub fn asset_id(&self) -> u32 {
        unsafe {
            self._tab
                .get::<u32>(Self::VT_ASSET_ID, Some(0))
                .unwrap()
        }
    }
}

impl flatbuffers::Verifiable for TelemetryPacket<'_> {
    #[inline]
    fn run_verifier(
        v: &mut flatbuffers::Verifier,
        pos: usize,
    ) -> Result<(), flatbuffers::InvalidFlatbuffer> {
        v.visit_table(pos)?
            .visit_field::<f32>("battery_voltage", Self::VT_BATTERY_VOLTAGE, false)?
            .visit_field::<f32>("cpu_temp", Self::VT_CPU_TEMP, false)?
            .visit_field::<f32>("altitude", Self::VT_ALTITUDE, false)?
            .visit_field::<u64>("timestamp", Self::VT_TIMESTAMP, false)?
            .visit_field::<u32>("asset_id", Self::VT_ASSET_ID, false)?
            .finish();
        Ok(())
    }
}

impl<'a> core::fmt::Debug for TelemetryPacket<'a> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut ds = f.debug_struct("TelemetryPacket");
        ds.field("battery_voltage", &self.battery_voltage());
        ds.field("cpu_temp", &self.cpu_temp());
        ds.field("altitude", &self.altitude());
        ds.field("timestamp", &self.timestamp());
        ds.field("asset_id", &self.asset_id());
        ds.finish()
    }
}

pub struct TelemetryPacketArgs {
    pub battery_voltage: f32,
    pub cpu_temp: f32,
    pub altitude: f32,
    pub timestamp: u64,
    pub asset_id: u32,
}

impl Default for TelemetryPacketArgs {
    #[inline]
    fn default() -> Self {
        TelemetryPacketArgs {
            battery_voltage: 0.0,
            cpu_temp: 0.0,
            altitude: 0.0,
            timestamp: 0,
            asset_id: 0,
        }
    }
}

pub struct TelemetryPacketBuilder<'a: 'b, 'b, A: flatbuffers::Allocator + 'a> {
    fbb_: &'b mut flatbuffers::FlatBufferBuilder<'a, A>,
    start_: flatbuffers::WIPOffset<flatbuffers::TableUnfinishedWIPOffset>,
}

impl<'a: 'b, 'b, A: flatbuffers::Allocator + 'a> TelemetryPacketBuilder<'a, 'b, A> {
    #[inline]
    pub fn add_battery_voltage(&mut self, battery_voltage: f32) {
        self.fbb_
            .push_slot::<f32>(TelemetryPacket::VT_BATTERY_VOLTAGE, battery_voltage, 0.0);
    }

    #[inline]
    pub fn add_cpu_temp(&mut self, cpu_temp: f32) {
        self.fbb_
            .push_slot::<f32>(TelemetryPacket::VT_CPU_TEMP, cpu_temp, 0.0);
    }

    #[inline]
    pub fn add_altitude(&mut self, altitude: f32) {
        self.fbb_
            .push_slot::<f32>(TelemetryPacket::VT_ALTITUDE, altitude, 0.0);
    }

    #[inline]
    pub fn add_timestamp(&mut self, timestamp: u64) {
        self.fbb_
            .push_slot::<u64>(TelemetryPacket::VT_TIMESTAMP, timestamp, 0);
    }

    #[inline]
    pub fn add_asset_id(&mut self, asset_id: u32) {
        self.fbb_
            .push_slot::<u32>(TelemetryPacket::VT_ASSET_ID, asset_id, 0);
    }

    #[inline]
    pub fn new(
        _fbb: &'b mut flatbuffers::FlatBufferBuilder<'a, A>,
    ) -> TelemetryPacketBuilder<'a, 'b, A> {
        let start = _fbb.start_table();
        TelemetryPacketBuilder {
            fbb_: _fbb,
            start_: start,
        }
    }

    #[inline]
    pub fn finish(self) -> flatbuffers::WIPOffset<TelemetryPacket<'a>> {
        let o = self.fbb_.end_table(self.start_);
        flatbuffers::WIPOffset::new(o.value())
    }
}

#[inline]
pub fn root_as_telemetry_packet(
    buf: &[u8],
) -> Result<TelemetryPacket<'_>, flatbuffers::InvalidFlatbuffer> {
    flatbuffers::root::<TelemetryPacket>(buf)
}

#[inline]
pub unsafe fn root_as_telemetry_packet_unchecked(buf: &[u8]) -> TelemetryPacket<'_> {
    unsafe { flatbuffers::root_unchecked::<TelemetryPacket>(buf) }
}

#[inline]
pub fn finish_telemetry_packet_buffer<'a, 'b, A: flatbuffers::Allocator + 'a>(
    fbb: &'b mut flatbuffers::FlatBufferBuilder<'a, A>,
    root: flatbuffers::WIPOffset<TelemetryPacket<'a>>,
) {
    fbb.finish(root, None);
}
