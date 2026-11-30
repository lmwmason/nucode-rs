//! BLE peripheral: advertises as "nucode" and serves the Battery Service, notifying a counter.
#![no_std]
#![no_main]

use defmt_rtt as _;
use embassy_futures::join::join;
use embassy_futures::select::select;
use nucode::prelude::*;
use panic_probe as _;
use trouble_host::prelude::*;

#[path = "ble_common.rs"]
mod ble_common;

const CONNECTIONS_MAX: usize = 1;
const L2CAP_CHANNELS_MAX: usize = 2;

#[gatt_server]
struct Server {
    battery_service: BatteryService,
}

#[gatt_service(uuid = service::BATTERY)]
struct BatteryService {
    #[characteristic(uuid = characteristic::BATTERY_LEVEL, read, notify, value = 10)]
    level: u8,
}

#[nucode::main]
async fn main(board: Board, spawner: Spawner) {
    let controller = ble_common::controller(board.p, &spawner);

    let address = Address::random([0xff, 0x8f, 0x1a, 0x05, 0xe4, 0xff]);
    let mut resources: HostResources<DefaultPacketPool, CONNECTIONS_MAX, L2CAP_CHANNELS_MAX> =
        HostResources::new();
    let stack = trouble_host::new(controller, &mut resources)
        .set_random_address(address)
        .build();
    let mut runner = stack.runner();
    let mut peripheral = stack.peripheral();

    let server = Server::new_with_config(GapConfig::Peripheral(PeripheralConfig {
        name: "nucode",
        appearance: &appearance::power_device::GENERIC_POWER_DEVICE,
    }))
    .unwrap();

    let _ = join(
        async {
            loop {
                if let Err(e) = runner.run().await {
                    defmt::panic!("ble host stopped: {:?}", defmt::Debug2Format(&e));
                }
            }
        },
        async {
            loop {
                let mut adv = [0u8; 31];
                let len = AdStructure::encode_slice(
                    &[
                        AdStructure::Flags(LE_GENERAL_DISCOVERABLE | BR_EDR_NOT_SUPPORTED),
                        AdStructure::IncompleteServiceUuids16(&[[0x0f, 0x18]]),
                        AdStructure::CompleteLocalName(b"nucode"),
                    ],
                    &mut adv[..],
                )
                .unwrap();
                let advertiser = peripheral
                    .advertise(
                        &Default::default(),
                        Advertisement::ConnectableScannableUndirected {
                            adv_data: &adv[..len],
                            scan_data: &[],
                        },
                    )
                    .await
                    .unwrap();
                defmt::info!("advertising");
                let conn = advertiser
                    .accept()
                    .await
                    .unwrap()
                    .with_attribute_server(&server)
                    .unwrap();
                defmt::info!("connected");

                let level = server.battery_service.level;
                let events = async {
                    loop {
                        if let GattConnectionEvent::Disconnected { reason } = conn.next().await {
                            defmt::info!("disconnected: {:?}", reason);
                            break;
                        }
                    }
                };
                let notify = async {
                    let mut tick: u8 = 0;
                    loop {
                        tick = tick.wrapping_add(1);
                        if level.notify(&conn, &tick, true).await.is_err() {
                            break;
                        }
                        delay_ms(2000).await;
                    }
                };
                select(events, notify).await;
            }
        },
    )
    .await;
}
