use std::sync::Arc;
use leptos::prelude::*;
use opendut_lea_components::{ButtonColor, ButtonSize, ButtonState, ConfirmationButton, FontAwesomeIcon, user_input_to_string};
use opendut_lea_components::tooltip::{Tooltip, TooltipDirection};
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

    let devices = create_read_slice(user_peer_descriptor,
        |peer_configuration| {
            Clone::clone(&peer_configuration.devices)
        }
    );

    let devices_using_interface = Signal::derive(move || {
        devices.with(|devices| {
            devices.iter()
                .cloned()
                .filter(|device| device.get().interface == Some(id))
                .map(|device| {
                    let device = device.get();
                    let name = user_input_to_string(device.name);
                    if name.is_empty() {
                        device.id.to_string()
                    } else {
                        name
                    }
                })
                .collect::<Vec<_>>()
        })
    });

    let button_state = Signal::derive(move || {
        if devices_using_interface.with(|devices| devices.is_empty()) {
            ButtonState::Enabled
        } else {
            ButtonState::Disabled
        }
    });

    let (interfaces_getter, interfaces_setter) = create_slice(user_peer_descriptor,
        |user_peer_descriptor| {
            Clone::clone(&user_peer_descriptor.network.network_interfaces)
        },
        |user_peer_descriptor, value| {
            user_peer_descriptor.network.network_interfaces = value
        }
    );

    let on_confirm = move || {
        if devices_using_interface.with_untracked(|devices| !devices.is_empty()) {
            return;
        }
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
    };

    let hide_tooltip = Signal::derive(move || {
        !matches!(button_state.get(), ButtonState::Disabled)
    });

    let tooltip_content = Arc::new(move || {
        let device_names = devices_using_interface.get();
        view! {
            <div class="content">
                <p>"Network interface can not be deleted while it is used by a device."</p>
                { (!device_names.is_empty()).then(|| view! {
                    <p>"Usage:"</p>
                    <ul>
                        { device_names.into_iter().map(|name| view! { <li>{ name }</li> }).collect_view() }
                    </ul>
                }) }
            </div>
        }.into_any()
    });

    view! {
        <Tooltip
            text=tooltip_content
            direction=TooltipDirection::Right
            is_hidden=hide_tooltip
        >
            <ConfirmationButton
                icon=FontAwesomeIcon::TrashCan
                color=ButtonColor::TextDanger
                size=ButtonSize::Normal
                state=button_state
                label="Remove Network Interface?"
                on_confirm
            />
        </Tooltip>
    }
}
