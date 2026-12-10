use leptos::prelude::*;

use network_interface_list::NetworkInterfaceList;
use opendut_lea_components::{user_input_to_string, InfoMessage};

use crate::peers::configurator::tabs::network::bridge_name_input::BridgeNameInput;
use crate::peers::configurator::tabs::network::network_interface_input::NetworkInterfaceInput;
use crate::peers::configurator::types::network::UserNetworkInterface;
use crate::peers::configurator::types::UserPeerDescriptor;

mod bridge_name_input;
mod network_interface_input;
mod network_interface_list;
mod delete_network_interface_button;

#[component]
pub fn NetworkTab(user_peer_descriptor: RwSignal<UserPeerDescriptor>) -> impl IntoView {

    fn sort_interfaces(interfaces: &mut [RwSignal<UserNetworkInterface>]) {
        interfaces.sort_by(|left, right| {
            let left = left.get();
            let right = right.get();
            let left_name = user_input_to_string(left.name.clone()).to_lowercase();
            let right_name = user_input_to_string(right.name.clone()).to_lowercase();

            left.kind
                .display_name()
                .cmp(right.kind.display_name())
                .then_with(|| left_name.cmp(&right_name))
        });
    }

    let (interfaces, set_interfaces) = create_slice(user_peer_descriptor,
         |user_peer_descriptor| {
             let mut interfaces = Clone::clone(&user_peer_descriptor.network.network_interfaces);
             sort_interfaces(&mut interfaces);
             interfaces
         },
         |user_peer_descriptor, mut value: Vec<RwSignal<UserNetworkInterface>>| {
             sort_interfaces(&mut value);
             user_peer_descriptor.network.network_interfaces = value;
         }
    );

    let draft = RwSignal::new(UserNetworkInterface::default());
    let editing_interface = RwSignal::new(None);

    view! {
        <InfoMessage
            text="An Interface is a physical or virtual networking port on the computer where EDGAR is installed."
        />
        <div class="box">
            <h5 class="title is-5">Network Interfaces</h5>
            <NetworkInterfaceInput
                interfaces
                draft
                editing_interface
                on_action = move |input| {
                    let mut interfaces = interfaces.get_untracked();
                    if let Some(interface) = interfaces.iter().find(|interface| interface.get_untracked().id == input.id) {
                        interface.set(input);
                    } else {
                        interfaces.push(RwSignal::new(input));
                    }
                    set_interfaces.set(interfaces);
                }
            />
            <label class="label">Configured Network Interfaces</label>
            <NetworkInterfaceList interfaces user_peer_descriptor draft editing_interface />
        </div>
        <div class="box">
            <BridgeNameInput user_peer_descriptor />
        </div>
    }
}
