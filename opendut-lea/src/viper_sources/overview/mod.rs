use crate::api::viper::list_viper_source_descriptors;
mod row;

use leptos::prelude::*;
use opendut_lea_components::{BasePageContainer, Breadcrumb, ButtonColor, ButtonSize, ButtonState, ErrorMessageTableRow, FontAwesomeIcon, IconButton, InfoMessage, OverviewTable, TableHeading, WarningMessage};
use opendut_model::viper::ViperSourceDescriptor;
use crate::viper_sources::components::CreateViperSourceButton;
use crate::viper_sources::overview::row::Row;

#[component(transparent)]
pub fn ViperSourcesOverview() -> impl IntoView {

    let refetch_viper_sources = RwSignal::new(());

    let viper_sources = list_viper_source_descriptors(Some(refetch_viper_sources.into()));

    let breadcrumbs = vec![
        Breadcrumb::new("Dashboard", "/"),
        Breadcrumb::new("VIPER Sources", "/viper_sources")
    ];

    let table_headings = vec![
        TableHeading::new(String::from("Name")),
        TableHeading::new(String::from("URL")),
        TableHeading::new(String::from("Action")).set_narrow(),
    ];

    view! {
        <BasePageContainer
            title="VIPER Sources"
            breadcrumbs
            controls=view! {
                <div class="buttons">
                    <CreateViperSourceButton />
                    <IconButton
                        icon=FontAwesomeIcon::ArrowsRotate
                        color=ButtonColor::Light
                        size=ButtonSize::Normal
                        state=ButtonState::Enabled
                        label="Refresh table of VIPER sources"
                        on_action=move || {
                            refetch_viper_sources.notify();
                        }
                    />
                </div>
            }
        >
        <WarningMessage
            text="VIPER is experimental and still under development. Features may change in future releases."
        />
        <InfoMessage
            text="A Source defines where to load your source code from, for defining the test behaviour."
        />
            <OverviewTable headings=table_headings>
                { move || Suspend::new(async move {
                    let viper_sources_result = viper_sources.await;

                    match viper_sources_result {
                        Ok(viper_sources) => {
                            view! {
                                <ViperSourceOverviewTable
                                    viper_sources
                                    refetch_viper_sources
                                />
                            }.into_any()
                        }
                        Err(error) => {
                            view! {
                                <ErrorMessageTableRow
                                    text=error
                                    on_retry=move || viper_sources.refetch()
                                />
                            }.into_any()
                        }
                    }

                })}
            </OverviewTable>
        </BasePageContainer>
    }
}

#[component]
fn ViperSourceOverviewTable(
    viper_sources: Vec<ViperSourceDescriptor>,
    refetch_viper_sources: RwSignal<()>,
) -> impl IntoView {

    if viper_sources.is_empty() {
        view! {
            <tr>
                <td colspan="999" class="has-text-centered">"No VIPER sources have been created yet"</td>
            </tr>
        }.into_any()
    } else {
        view! {
            <For
                each = move || viper_sources.clone()
                key = |viper_source| viper_source.id
                children = { move |viper_source_descriptor| {

                    let on_delete = move || {
                        refetch_viper_sources.notify();
                    };

                    view! {
                        <Row
                            viper_source_descriptor=RwSignal::new(viper_source_descriptor)
                            on_delete
                        />
                    }
                }}
            />
        }.into_any()
    }
}
