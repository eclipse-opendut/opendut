use std::ops::Not;
use leptos::prelude::*;
use opendut_auth::types::Claims;
use opendut_lea_components::{BasePageContainer, Breadcrumb, FontAwesomeIcon, IconText, ProfilePicture, ProfilePictureSize};
use crate::user::DEFAULT_KEYCLOAK_ROLES;
use super::user_access_section::UserAccessSection;
use super::user_detail_card::UserDetailCard;

struct UserData {
    preferred_username: Option<String>,
    name: String,
    email: Option<String>,
    roles: Vec<String>,
    groups: Vec<String>,
}

#[component]
pub fn UserProfileView(
    #[prop(into, optional)] claims: Option<Claims>,
) -> impl IntoView {

    let breadcrumbs = vec![
        Breadcrumb::new("Dashboard", "/"),
        Breadcrumb::new("User Profile", "/user")
    ];

    let data = match claims {
        Some(claims) => {
            let roles = claims.additional_claims.roles.into_iter().filter(| role | {
                DEFAULT_KEYCLOAK_ROLES.contains(&role.as_str()).not()
            }).collect::<Vec<_>>();

            let groups  = claims.additional_claims.groups.into_iter().map(| group | {
                group.replace('/', "")
            }).collect::<Vec<_>>();

            UserData {
                preferred_username: Some(claims.preferred_username),
                name: claims.name,
                email: Some(claims.email),
                roles,
                groups,
            }
        }
        None => {
            UserData {
                preferred_username: None,
                name: String::from("Unknown User"),
                email: None,
                roles: Vec::new(),
                groups: Vec::new(),
            }
        }
    };

    let UserData { preferred_username, name, email, roles, groups} = data;

    view! {
        <BasePageContainer
            title="User Profile"
            breadcrumbs=breadcrumbs
            controls=view! { <> }
        >
            <section class="mt-4">
                <div class="columns is-multiline">
                    <div class="column is-half is-flex">
                        <div class="box is-flex-grow-1 mb-0">
                            <div class="columns is-mobile is-vcentered m-0">
                                <div class="column is-narrow">
                                    <ProfilePicture name=name.clone() size=ProfilePictureSize::Large />
                                </div>
                                <div class="column is-clipped">
                                    <h3 class="title is-5 mb-1"> { name } </h3>
                                    <div class="has-text-grey">
                                        {match preferred_username {
                                            Some(username) => view! {
                                                <IconText icon=FontAwesomeIcon::At text=username />
                                            }.into_any(),
                                            None => view! { <p class="is-italic">"No username provided"</p> }.into_any(),
                                        }}
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                    <div class="column is-half is-flex">
                        <UserDetailCard icon=FontAwesomeIcon::Email label="Email" center_content=true>
                            {match email {
                                Some(email) => view! { <p>{ email }</p> }.into_any(),
                                None => view! { <p class="has-text-grey is-italic">"No email provided"</p> }.into_any(),
                            }}
                        </UserDetailCard>
                    </div>
                </div>
            </section>
            <section class="mt-5">
                <div class="box">
                        <UserAccessSection
                            icon=FontAwesomeIcon::Shield
                            label="Roles"
                            empty_text="No roles assigned"
                            items=roles
                        />
                    <hr class="my-4" />
                        <UserAccessSection
                            icon=FontAwesomeIcon::Group
                            label="Groups"
                            empty_text="No groups assigned"
                            items=groups
                        />
                </div>
            </section>
        </BasePageContainer>
    }
}
