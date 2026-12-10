use std::ops::Not;
use leptos::prelude::*;
use opendut_lea_components::{InputType, SimpleButton, Toggle};
use opendut_model::util::net::{NetworkInterfaceDescriptor, NetworkInterfaceId, NetworkInterfaceName, NetworkInterfaceNameError};

use crate::components::{ButtonColor, ButtonSize, ButtonState, FontAwesomeIcon, IconButton, UserInput, UserInputValue};
use crate::components::NON_BREAKING_SPACE;
use crate::peers::configurator::types::network::{InterfaceKind, UserNetworkInterface, parse_bitrate, parse_sample_point};

#[component]
pub fn NetworkInterfaceInput<A>(
    interfaces: Signal<Vec<RwSignal<UserNetworkInterface>>>,
    draft: RwSignal<UserNetworkInterface>,
    editing_interface: RwSignal<Option<NetworkInterfaceId>>,
    on_action: A
) -> impl IntoView
where A: Fn(UserNetworkInterface) + 'static {

    let (interface_name_getter, interface_name_setter) = create_slice(
        draft,
        |input| input.name.clone(),
        |input, value| input.name = value
    );

    let (getter_type, setter_type) = create_slice(
        draft,
        |input| input.kind,
        |input, value| input.kind = value
    );

    let name_filter = move |name: NetworkInterfaceName| {
        interfaces.with(|interfaces| {
            interfaces.iter()
                .cloned()
                .filter(|interface| {
                    Some(interface.get().id) != editing_interface.get()
                        && interface.get().name.right().is_some_and(|value| value.trim() == name.name())
                })
                .collect::<Vec<_>>()
        })
    };

    let name_validator = move |input: String| {
        match NetworkInterfaceName::try_from(input.trim()) {
            Ok(name) => {
                if name_filter(name.clone()).is_empty().not() {
                    UserInputValue::Both("A network interface with that name has already been configured.".to_string(), input)
                } else {
                    UserInputValue::Right(input)
                }
            }
            Err(cause) => {
                match cause {
                    NetworkInterfaceNameError::TooLong { value, max } => {
                        UserInputValue::Both(format!("A network interface name must be at most {max} characters long."), value)
                    },
                    NetworkInterfaceNameError::Empty => {
                        UserInputValue::Left(String::from(NON_BREAKING_SPACE))
                    },
                }
            }
        }
    };

    let can_add = move || {
        let input = draft.get();
        input.is_valid() && input.name.right().is_some_and(|name| {
            NetworkInterfaceName::try_from(name.trim()).is_ok_and(|name| name_filter(name).is_empty())
        })
    };

    let button_state = Signal::derive(move || {
        if can_add() { ButtonState::Enabled } else { ButtonState::Disabled }
    });

    let reset_draft = move || {
        editing_interface.set(None);
        draft.set(UserNetworkInterface::default());
    };
    
    view! {
        <div class="is-flex is-align-items-center">
            <div class="is-flex is-align-items-stretch">
                <UserInput
                    getter = interface_name_getter
                    setter = interface_name_setter
                    validator = name_validator
                    label = "Name"
                    placeholder = "eth0"
                />
                <div class="field ml-4">
                    <label class="label">Type</label>
                    <div class="field has-addons">
                        <p class="control">
                            <SimpleButton
                                text="Ethernet"
                                color=move || if matches!(getter_type.get(), InterfaceKind::Ethernet) { ButtonColor::Primary } else { ButtonColor::Light }
                                on_action=move || setter_type.set(InterfaceKind::Ethernet)
                            />
                        </p>
                        <p class="control">
                            <SimpleButton
                                text="CAN"
                                color=move || if matches!(getter_type.get(), InterfaceKind::Can) { ButtonColor::Primary } else { ButtonColor::Light }
                                on_action=move || setter_type.set(InterfaceKind::Can)
                            />
                        </p>
                        <p class="control">
                            <SimpleButton
                                text="VCAN"
                                color=move || if matches!(getter_type.get(), InterfaceKind::Vcan) { ButtonColor::Primary } else { ButtonColor::Light }
                                on_action=move || setter_type.set(InterfaceKind::Vcan)
                            />
                        </p>
                    </div>
                </div>
            </div>
            <div class="ml-4 is-flex is-align-items-flex-end">
                <IconButton
                    icon = Signal::derive(move || if editing_interface.get().is_some() { FontAwesomeIcon::Save } else { FontAwesomeIcon::Plus })
                    color = ButtonColor::Success
                    size = ButtonSize::Normal
                    state = button_state
                    label = Signal::derive(move || if editing_interface.get().is_some() { "Save network interface".to_string() } else { "Add network interface".to_string() })
                    show_label = true
                    on_action = move || {
                        if can_add()
                            && let Ok(interface) = NetworkInterfaceDescriptor::try_from(draft.get_untracked()) {
                            on_action(UserNetworkInterface::from(interface));
                            reset_draft();
                        }
                    }
                />
                <Show when=move || editing_interface.get().is_some()>
                    <div class="ml-2">
                        <IconButton
                            icon = FontAwesomeIcon::XMark
                            color = ButtonColor::Light
                            size = ButtonSize::Normal
                            state = ButtonState::Enabled
                            label = "Cancel"
                            show_label = true
                            on_action = move || reset_draft()
                        />
                    </div>
                </Show>
            </div>
        </div>
        <Show when=move || getter_type.get() == InterfaceKind::Can>
            <CanView draft />
        </Show>
    }
}

#[component]
fn CanView(draft: RwSignal<UserNetworkInterface>) -> impl IntoView {

    let (bitrate_getter, bitrate_setter) = create_slice(
        draft,
        |input| input.bitrate.clone(),
        |input, value| input.bitrate = value
    );
    let (sample_point_getter, sample_point_setter) = create_slice(
        draft,
        |input| input.sample_point.clone(),
        |input, value| input.sample_point = value
    );
    let (data_bitrate_getter, data_bitrate_setter) = create_slice(
        draft,
        |input| input.data_bitrate.clone(),
        |input, value| input.data_bitrate = value
    );
    let (data_sample_point_getter, data_sample_point_setter) = create_slice(
        draft,
        |input| input.data_sample_point.clone(),
        |input, value| input.data_sample_point = value
    );

    let (can_fd_getter_type, can_fd_setter_type) = create_slice(
        draft,
        |input| input.fd,
        |input, value| input.fd = value
    );

    view! {
        <div class="is-flex is-align-items-center mb-3">
            <div class="mr-3">
                <UserInput
                    getter = bitrate_getter
                    setter = bitrate_setter
                    validator = bitrate_validator
                    input_type = InputType::Number
                    min=0.0
                    label = "Bitrate (kb/s)"
                    placeholder = "500"
                />
            </div>
            <div class="mr-3">
                <UserInput
                    getter = sample_point_getter
                    setter = sample_point_setter
                    validator = sample_points_validator
                    input_type = InputType::Number
                    min=0.0
                    max=0.999
                    step=0.001
                    label = "Sample Point"
                    placeholder = "0.000 .. 0.999"
                />
            </div>
            <p class="mr-3">
                <Toggle
                    is_active=can_fd_getter_type
                    on_action=move || can_fd_setter_type.set(!can_fd_getter_type.get())
                    right_text="CAN FD"
                />
            </p>

            <Show when=move  || can_fd_getter_type.get()>
                <CanFDView
                    data_bitrate_getter
                    data_bitrate_setter
                    data_sample_point_getter
                    data_sample_point_setter
                />
            </Show>
        </div>
    }
}

#[component]
fn CanFDView(
    data_bitrate_getter: Signal<UserInputValue>,
    data_bitrate_setter: SignalSetter<UserInputValue>,
    data_sample_point_getter: Signal<UserInputValue>,
    data_sample_point_setter: SignalSetter<UserInputValue>,
) -> impl IntoView {
    view! {
        <div class="is-flex">
            <div class="mr-3">
                <UserInput
                    getter = data_bitrate_getter
                    setter = data_bitrate_setter
                    validator = bitrate_validator
                    input_type = InputType::Number
                    min=0.0
                    label = "Data Bitrate (kb/s)"
                    placeholder = "1000"
                />
            </div>
            <div>
                <UserInput
                    getter = data_sample_point_getter
                    setter = data_sample_point_setter
                    validator = sample_points_validator
                    input_type = InputType::Number
                    min=0.0
                    max=0.999
                    step=0.001
                    label = "Data Sample Point"
                    placeholder = "0.000 .. 0.999"
                />
            </div>
        </div>
    }
}

fn bitrate_validator(input: String) -> UserInputValue {
    match parse_bitrate(&input) {
        Ok(_) => UserInputValue::Right(input),
        Err(_) => UserInputValue::Both("Enter a valid bitrate in kb/s.".to_string(), input),
    }
}

fn sample_points_validator(input: String) -> UserInputValue {
    match parse_sample_point(&input) {
        Ok(_) => UserInputValue::Right(input),
        Err(_) => UserInputValue::Both("Range must be between 0.000 and 0.999.".to_string(), input),
    }
}

#[cfg(test)]
mod test {
    use crate::peers::configurator::tabs::network::network_interface_input::{bitrate_validator, sample_points_validator};

    #[test]
    fn test_bitrate_validator_succeeds() {
        let input = "500".to_string();
        let validator_function = bitrate_validator(input);
        assert!(validator_function.is_right());
    }

    #[test]
    fn test_bitrate_validator_fails() {
        let input = "5000abc".to_string();
        let validator_function = bitrate_validator(input);
        assert!(validator_function.is_both());

        let input = "".to_string();
        let validator_function = bitrate_validator(input);
        assert!(validator_function.is_both());

        let input = " ".to_string();
        let validator_function = bitrate_validator(input);
        assert!(validator_function.is_both());
    }

    #[test]
    fn test_sample_points_validator_succeeds() {
        let input = "0.000".to_string();
        let validator_function = sample_points_validator(input);
        assert!(validator_function.is_right());
    }

    #[test]
    fn test_sample_points_validator_fails() {
        let input = "1.0".to_string();
        let validator_function = sample_points_validator(input);
        assert!(validator_function.is_both());

        let input = "-5.05".to_string();
        let validator_function = sample_points_validator(input);
        assert!(validator_function.is_both());

        let input = "".to_string();
        let validator_function = sample_points_validator(input);
        assert!(validator_function.is_both());

        let input = " ".to_string();
        let validator_function = sample_points_validator(input);
        assert!(validator_function.is_both());
    }
}
