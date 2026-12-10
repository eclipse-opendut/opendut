use std::sync::Arc;
use leptos::prelude::*;
use opendut_lea_components::{use_toaster, ButtonColor, ButtonSize, ButtonState, ConfirmationButton, FontAwesomeIcon, Toast, user_input_to_string};
use opendut_model::util::net::NetworkInterfaceId;
use crate::peers::configurator::types::network::UserNetworkInterface;
use crate::peers::configurator::types::UserPeerDescriptor;

#[component]
pub fn DeleteNetworkInterfaceButton(
    user_peer_descriptor: RwSignal<UserPeerDescriptor>,
    id: NetworkInterfaceId,
    draft: RwSignal<UserNetworkInterface>,
    editing_interface: RwSignal<Option<NetworkInterfaceId>>,
) -> impl IntoView {

    let toaster = use_toaster();

    let devices = create_read_slice(user_peer_descriptor,
        |peer_configuration| {
            Clone::clone(&peer_configuration.devices)
        }
    );

    let interfaces_used_by_a_device = move || {
        devices.with(|devices| {
            devices.iter()
                .cloned()
                .flat_map(|device_configuration| device_configuration.get_untracked().interface)
                .collect::<Vec<_>>()
        })
    };

    let (interfaces_getter, interfaces_setter) = create_slice(user_peer_descriptor,
        |user_peer_descriptor| {
            Clone::clone(&user_peer_descriptor.network.network_interfaces)
        },
        |user_peer_descriptor, value| { 
            user_peer_descriptor.network.network_interfaces = value
        }
    );

    let deletion_failed_action = Action::new(move |interface_to_delete: &NetworkInterfaceId| {
        let toaster = Arc::clone(&toaster);
        let devices_with_interface = devices.get_untracked().into_iter()
            .filter(|device| {
                device.get_untracked().interface == Some(*interface_to_delete)
            })
            .map(|device| {
                let device = device.get_untracked();
                let name = user_input_to_string(device.name);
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
    
    let on_confirm = move || {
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
            if editing_interface.get_untracked() == Some(id) {
                editing_interface.set(None);
                draft.set(UserNetworkInterface::default());
            }
        }
    };
    
    view! {
        <ConfirmationButton
            icon=FontAwesomeIcon::TrashCan
            color=ButtonColor::TextDanger
            size=ButtonSize::Normal
            state=ButtonState::Enabled
            label="Remove Network Interface?"
            on_confirm
        />
    }
}
