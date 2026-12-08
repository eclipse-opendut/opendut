use leptos::prelude::*;
use opendut_lea_components::{user_input_to_string, OverviewTable, OverviewTableCell, TableHeading};
use crate::peers::configurator::tabs::network::delete_network_interface_button::DeleteNetworkInterfaceButton;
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

    let headings = vec![
        TableHeading::new("Interface Name".into()),
        TableHeading::new("Type".into()),
        TableHeading::new("Bitrate (kb/s)".into()),
        TableHeading::new("Sample Point".into()),
        TableHeading::new("CAN FD".into()),
        TableHeading::new("Data Bitrate (kb/s)".into()),
        TableHeading::new("Data Sample Point".into()),
        TableHeading::new(String::new()).set_narrow(),
    ];

    view! {
        <OverviewTable headings>
            { interface_name_list }
        </OverviewTable>
    }
}

#[component]
fn Row(
    network_interface: RwSignal<UserNetworkInterface>,
    user_peer_descriptor: RwSignal<UserPeerDescriptor>,
) -> impl IntoView {

    let user_network_interface = Signal::derive(
        move || network_interface.get()
    );
    let network_interface_name = move || user_input_to_string(user_network_interface.get().name);


    let network_interface_function = move || {
        let user_network_interface = user_network_interface.get_untracked();

        let network_configuration_id = user_network_interface.id;

        let display_name = user_network_interface.kind.display_name();
        if let InterfaceKind::Can = user_network_interface.kind {
            (
                network_configuration_id,
                display_name,
                user_input_to_string(user_network_interface.bitrate),
                user_input_to_string(user_network_interface.sample_point),
                user_network_interface.fd.to_string(),
                user_input_to_string(user_network_interface.data_bitrate),
                user_input_to_string(user_network_interface.data_sample_point),
            )
        } else {
            (network_configuration_id, display_name, "-".into(), "-".into(), "-".into(), "-".into(), "-".into())
        }
    };

    let (id, network_type, bitrate, sample_point, fd, data_bitrate, data_sample_point) = network_interface_function();

    view! {
        <tr>
            <OverviewTableCell>
                { network_interface_name }
            </OverviewTableCell>
            <OverviewTableCell>
                { network_type }
            </OverviewTableCell>
            <OverviewTableCell>
                { bitrate }
            </OverviewTableCell>
            <OverviewTableCell>
                { sample_point }
            </OverviewTableCell>
            <OverviewTableCell>
                { fd }
            </OverviewTableCell>
            <OverviewTableCell>
                { data_bitrate }
            </OverviewTableCell>
            <OverviewTableCell>
                { data_sample_point }
            </OverviewTableCell>
            <OverviewTableCell>
                <DeleteNetworkInterfaceButton
                    user_peer_descriptor
                    id
                />
            </OverviewTableCell>
        </tr>
    }
}
