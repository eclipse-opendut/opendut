use std::sync::Arc;

use leptos::prelude::*;
use crate::components::{Toast, use_toaster, UserInputValue};
use opendut_model::util::net::NetworkInterfaceId;
use crate::peers::configurator::types::network::{InterfaceKind, UserNetworkInterface};
use crate::peers::configurator::types::UserPeerDescriptor;

#[component]
pub fn NetworkInterfaceList(
    interfaces: Signal<Vec<RwSignal<UserNetworkInterface>>>,
    user_peer_descriptor: RwSignal<UserPeerDescriptor>
) -> impl IntoView {

    let interface_name_list = move || {
        interfaces.with(|interface_names| {
            interface_names.iter()
                .cloned()
                .map(|interface| {
                    view! {
                        <Row
                            network_interface=interface
                            user_peer_descriptor
                        />
                    }
                })
                .collect::<Vec<_>>()
        })
    };

    view! {
        <div class="tags are-medium">
            <table class="table is-hoverable is-fullwidth">
                <thead>
                    <tr>
                        <th class="is-narrow">"Interface Name"</th>
                        <th class="is-narrow">"Type"</th>
                        <th class="is-narrow">"Bitrate (kb/s)"</th>
                        <th class="is-narrow">"Sample Point"</th>
                        <th class="is-narrow">"CAN FD"</th>
                        <th class="is-narrow">"Data Bitrate (kb/s)"</th>
                        <th class="is-narrow">"Data Sample Point"</th>
                        <th class="is-narrow"></th>
                    </tr>
                </thead>
                <tbody>
                    { interface_name_list }
                </tbody>
            </table>
        </div>
    }
}


#[component]
fn Row(
    network_interface: RwSignal<UserNetworkInterface>,
    user_peer_descriptor: RwSignal<UserPeerDescriptor>,
) -> impl IntoView {

    let toaster = use_toaster();

    let (interfaces_getter, interfaces_setter) = create_slice(user_peer_descriptor,
      |user_peer_descriptor| {
          Clone::clone(&user_peer_descriptor.network.network_interfaces)
      },
      |user_peer_descriptor, value| {
          user_peer_descriptor.network.network_interfaces = value
      }
    );

    let devices = create_read_slice(user_peer_descriptor,
        |peer_configuration| {
            Clone::clone(&peer_configuration.devices)
        }
    );

    let user_input_string = move |user_input| {
        match user_input {
            UserInputValue::Left(_) => String::new(),
            UserInputValue::Right(value) => value.to_owned(),
            UserInputValue::Both(_, value) => value.to_owned(),
        }
    };

    let interfaces_used_by_a_device = move || {
        devices.with(|devices| {
            devices.iter()
                .cloned()
                .flat_map(|device_configuration| device_configuration.get_untracked().interface)
                .collect::<Vec<_>>()
        })
    };

    let deletion_failed_action = Action::new(move |interface_to_delete: &NetworkInterfaceId| {
        let toaster = Arc::clone(&toaster);
        let devices_with_interface = devices.get_untracked().into_iter()
            .filter(|device| {
                device.get_untracked().interface == Some(*interface_to_delete)
            })
            .map(|device| {
                let device = device.get_untracked();
                let name = user_input_string(device.name);
                if name.is_empty() {
                    device.id.to_string()
                } else {
                    name
                }
            })
            .collect::<Vec<_>>();
        async move {
            toaster.toast(
                Toast::builder()
                    .simple(format!("Network interface could not be deleted due to it being used in following devices: {}", devices_with_interface.join(", ")))
                    .error(),
            )
        }
    });

    let user_network_interface = Signal::derive(
        move || network_interface.get()
    );
    let network_interface_name = move || user_input_string(user_network_interface.get().name);


    let network_interface_function = move || {
        let user_network_interface = user_network_interface.get_untracked();

        let network_configuration_id = user_network_interface.id;

        let display_name = user_network_interface.kind.display_name();
        if let InterfaceKind::Can = user_network_interface.kind {
            (
                network_configuration_id,
                display_name,
                user_input_string(user_network_interface.bitrate),
                user_input_string(user_network_interface.sample_point),
                user_network_interface.fd.to_string(),
                user_input_string(user_network_interface.data_bitrate),
                user_input_string(user_network_interface.data_sample_point),
            )
        } else {
            (network_configuration_id, display_name, "-".into(), "-".into(), "-".into(), "-".into(), "-".into())
        }
    };

    let (id, network_type, bitrate, sample_point, fd, data_bitrate, data_sample_point) = network_interface_function();

    view! {
        <tr>
            <td class="is-vcentered">
                { network_interface_name }
            </td>
            <td class="is-vcentered">
                { network_type }
            </td>
            <td class="is-vcentered">
                { bitrate }
            </td>
            <td class="is-vcentered">
                { sample_point }
            </td>
            <td class="is-vcentered">
                { fd }
            </td>
            <td class="is-vcentered">
                { data_bitrate }
            </td>
            <td class="is-vcentered">
                { data_sample_point }
            </td>
            <td class="is-vcentered">
                <button class="delete button is-danger"
                    on:click=move |_| {
                        if interfaces_used_by_a_device().contains(&id) {
                            deletion_failed_action.dispatch(id);
                        } else {
                            let remaining_interfaces = interfaces_getter.with_untracked(|interfaces| {
                                interfaces.iter()
                                    .filter(|&interface| id != interface.get_untracked().id)
                                    .cloned()
                                    .collect::<Vec<_>>()
                            });
                            interfaces_setter.set(remaining_interfaces);
                        }
                    }
                ></button>
            </td>
        </tr>
    }
}
