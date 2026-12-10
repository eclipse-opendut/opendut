use leptos::prelude::*;
use opendut_model::util::net::NetworkInterfaceId;
use opendut_lea_components::{user_input_to_string, OverviewTable, OverviewTableCell, TableHeading, Divider, Tag, ButtonColor, IconButton, FontAwesomeIcon, ButtonSize, ButtonState};
use crate::peers::configurator::tabs::network::delete_network_interface_button::DeleteNetworkInterfaceButton;
use crate::peers::configurator::types::network::{InterfaceKind, UserNetworkInterface};
use crate::peers::configurator::types::UserPeerDescriptor;

#[component]
pub fn NetworkInterfaceList(
    interfaces: Signal<Vec<RwSignal<UserNetworkInterface>>>,
    user_peer_descriptor: RwSignal<UserPeerDescriptor>,
    draft: RwSignal<UserNetworkInterface>,
    editing_interface: RwSignal<Option<NetworkInterfaceId>>,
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
                            draft
                            editing_interface
                        />
                    }
                })
                .collect::<Vec<_>>()
        })
    };

    let headings = vec![
        TableHeading::new("Interface Name".into()),
        TableHeading::new("Type".into()),
        TableHeading::new("Configuration".into()),
        TableHeading::new("Action".into()).set_narrow(),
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
    draft: RwSignal<UserNetworkInterface>,
    editing_interface: RwSignal<Option<NetworkInterfaceId>>,
) -> impl IntoView {

    let user_network_interface = Signal::derive(
        move || network_interface.get()
    );
    let network_interface_name = move || user_input_to_string(user_network_interface.get().name);


    let id = user_network_interface.get_untracked().id;
    let network_type = move || user_network_interface.get().kind.display_name();

    view! {
        <tr>
            <OverviewTableCell>
                { network_interface_name }
            </OverviewTableCell>
            <OverviewTableCell>
                <div class="is-flex is-align-items-center is-flex-wrap-wrap">
                    <p class="pr-3"> { network_type } </p>
                    { move || {
                        let interface = user_network_interface.get();
                        (interface.kind == InterfaceKind::Can && interface.fd).then(|| view! {
                            <Tag text="FD" color=ButtonColor::InfoLight />
                        })
                    } }
                </div>
            </OverviewTableCell>
            <OverviewTableCell>
                {
                    move || {
                        let interface = user_network_interface.get();
                        match interface.kind {
                            InterfaceKind::Can => view! {
                                <div class="is-flex is-align-items-center">
                                    <ConfigurationItem
                                        label="Bitrate"
                                        value=user_input_to_string(interface.bitrate)
                                        unit="kb/s"
                                    />
                                    <ConfigurationItem
                                        label="Sample Point"
                                        value=user_input_to_string(interface.sample_point)
                                    />
                                    { interface.fd.then(|| view! {
                                        <Divider is_vertical=true />
                                        <ConfigurationItem
                                            label="Data Bitrate"
                                            value=user_input_to_string(interface.data_bitrate)
                                            unit="kb/s"
                                        />
                                        <ConfigurationItem
                                            label="Data Sample Point"
                                            value=user_input_to_string(interface.data_sample_point)
                                        />
                                    }) }
                                </div>
                            }.into_any(),
                            InterfaceKind::Ethernet | InterfaceKind::Vcan => view! {
                                <span class="has-text-grey">"-"</span>
                            }.into_any(),
                        }
                    }
                }
            </OverviewTableCell>
            <OverviewTableCell>
                <div class="is-flex is-pulled-right">
                    <span class="pr-2">
                        <IconButton
                            icon=FontAwesomeIcon::Edit
                            color=ButtonColor::TextWarning
                            size=ButtonSize::Normal
                            state=ButtonState::Enabled
                            label="Edit Network Interface"
                            on_action=move || {
                                draft.set(network_interface.get_untracked());
                                editing_interface.set(Some(id));
                            }
                        />
                    </span>
                    <DeleteNetworkInterfaceButton user_peer_descriptor id />
                </div>
            </OverviewTableCell>
        </tr>
    }
}

#[component]
fn ConfigurationItem(
    label: &'static str,
    value: String,
    #[prop(optional)] unit: Option<&'static str>,
) -> impl IntoView {
    view! {
        <dl class="is-flex is-flex-shrink-0">
            <div class="mr-5">
                <p class="is-size-7 has-text-grey-dark">{ label }</p>
                <p class="has-text-weight-semibold is-flex is-align-items-baseline">
                    { value }
                    {
                        unit.map(|unit| {
                            view! {
                                <span class="is-size-7 has-text-grey has-text-weight-normal ml-1">
                                    {unit}
                                </span>
                            }
                        })
                    }
                </p>
            </div>
        </dl>
    }
}
