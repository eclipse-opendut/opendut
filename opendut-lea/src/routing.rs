use leptos::prelude::*;
use leptos_router::NavigateOptions;
use tracing::info;
use ::url::Url;

use opendut_model::cluster::ClusterId;
use opendut_model::peer::PeerId;

use crate::components::BasePageContainer;
pub use routes::AppRoutes;
use url_encode::UrlEncodable;

pub mod path {
    #![allow(non_upper_case_globals)]

    pub const dashboard: &str = "/";
    pub const about: &str = "/about";
    pub const documentation: &str = "/docs/";
    pub const downloads: &str = "/downloads";
    pub const clusters_overview: &str = "/clusters";
    pub const error: &str = "/error";
    pub const licenses: &str = "/licenses";
    pub const peers_overview: &str = "/peers";
    pub const user: &str = "/user";
    #[cfg(feature = "viper")]
    pub const viper_sources_overview: &str = "/viper_sources";
    #[cfg(feature = "viper")]
    pub const viper_tests_overview: &str = "/viper_tests";
}

#[derive(Clone)]
pub enum WellKnownRoutes {
    ClustersOverview,
    ClusterConfigurator { id: ClusterId },
    PeersOverview,
    PeerConfigurator { id: PeerId },
    #[cfg(feature = "viper")]
    ViperSourcesOverview,
    #[cfg(feature = "viper")]
    ViperSourceConfigurator { id: opendut_model::viper::ViperSourceId },
    #[cfg(feature = "viper")]
    ViperTestsOverview,
    #[cfg(feature = "viper")]
    ViperTestConfigurator { id: opendut_model::viper::ViperTestId },
    ErrorPage { title: String, text: String, details: Option<String> },
}

impl WellKnownRoutes {

    fn route(&self, base: &Url) -> Url {
        match self {
            WellKnownRoutes::ClustersOverview => {
                base.join(path::clusters_overview)
                    .expect("ClustersOverview route should be valid.")
            },
            WellKnownRoutes::ClusterConfigurator { id } => {
                base.join(&format!("/clusters/{}/configure/general", id.url_encode()))
                    .expect("ClusterConfigurator route should be valid.")
            },
            WellKnownRoutes::PeersOverview => {
                base.join(path::peers_overview)
                    .expect("PeerOverview route should be valid.")
            },
            WellKnownRoutes::PeerConfigurator { id } => {
                base.join(&format!("/peers/{}/configure/general", id.url_encode()))
                    .expect("PeerConfigurator route should be valid.")
            },
            #[cfg(feature = "viper")]
            WellKnownRoutes::ViperSourcesOverview => {
                base.join(path::viper_sources_overview)
                    .expect("SourcesOverview route should be valid.")
            }
            #[cfg(feature = "viper")]
            WellKnownRoutes::ViperSourceConfigurator { id } => {
                base.join(&format!("/viper_sources/{}/configure/general", id.url_encode()))
                    .expect("SourcesConfigurator route should be valid.")
            }
            #[cfg(feature = "viper")]
            WellKnownRoutes::ViperTestsOverview => {
                base.join(path::viper_tests_overview)
                    .expect("TestsOverview route should be valid.")
            }
            #[cfg(feature = "viper")]
            WellKnownRoutes::ViperTestConfigurator { id } => {
                base.join(&format!("/viper_tests/{}/configure/general", id.url_encode()))
                    .expect("TestConfigurator route should be valid.")
            }
            WellKnownRoutes::ErrorPage { title, text, details } => {
                let mut url = base.join(path::error).unwrap();
                {
                    let mut query = url.query_pairs_mut();
                    query.append_pair("title", title);
                    query.append_pair("text", text);
                    if let Some(details) = details {
                        query.append_pair("details", details);
                    }
                }
                url
            }
        }
    }
}

mod routes {
    use leptos::prelude::*;
    use leptos_router::components::{Redirect, Route, ProtectedRoute, Routes};
    use leptos_router::{path};

    use crate::clusters::{ClusterConfigurator, ClustersOverview};
    use crate::dashboard::Dashboard;
    use crate::error::ErrorPage;
    use crate::licenses::LicensesOverview;
    use crate::peers::{PeerConfigurator, PeersOverview};
    use crate::routing::NotFound;
    use crate::user::{UserAuthenticationSignal, UserOverview};
    use crate::about::AboutOverview;
    use crate::downloads::Downloads;
    use crate::components::{Initialized, AppGlobalsResource};
    use crate::components::LoadingSpinner;
    use crate::components::auth::LoginPage;

    #[component]
    pub fn AppRoutes(app_globals: AppGlobalsResource) -> impl IntoView {
        let user = use_context::<UserAuthenticationSignal>().expect("UserAuthenticationSignal should be provided in the context.");
        
        let is_authenticated = Memo::new(move |_| user.with(|user| user.is_authenticated()));
        let opendut_user = move || is_authenticated.get();

        view! {
            <Routes fallback=NotFound>
                <ProtectedRoute
                    path=path!("/")
                    view=move || view! { <Initialized app_globals><Dashboard/></Initialized> }
                    condition=opendut_user
                    fallback=LoadingSpinner
                    redirect_path=|| "/login"
                />
                <ProtectedRoute
                    path=path!("/clusters")
                    view=move || view! { <Initialized app_globals><ClustersOverview/></Initialized> }
                    condition=opendut_user
                    fallback=LoadingSpinner
                    redirect_path=|| "/login"
                />
                <Route
                    path=path!("/clusters/:id")
                    view=ConfiguratorRedirect
                />
                <Route
                    path=path!("/clusters/:id/configure")
                    view=ConfiguratorRedirect
                />
                <ProtectedRoute
                    path=path!("/clusters/:id/configure/:tab")
                    view=move || view! { <Initialized app_globals><ClusterConfigurator/></Initialized> }
                    condition=opendut_user
                    fallback=LoadingSpinner
                    redirect_path=|| "/login"
                />
                <ProtectedRoute
                    path=path!("/peers")
                    view=move || view! { <Initialized app_globals><PeersOverview/></Initialized> }
                    condition=opendut_user
                    fallback=LoadingSpinner
                    redirect_path=|| "/login"
                />
                <Route
                    path=path!("/peers/:id")
                    view=ConfiguratorRedirect
                />
                <Route
                    path=path!("/peers/:id/configure")
                    view=ConfiguratorRedirect
                />
                <ProtectedRoute
                    path=path!("/peers/:id/configure/:tab")
                    view=move || view! { <Initialized app_globals><PeerConfigurator/></Initialized> }
                    condition=opendut_user
                    fallback=LoadingSpinner
                    redirect_path=|| "/login"
                />
                <ProtectedRoute
                    path=path!("/viper_sources")
                    view=move || {
                        #[cfg(feature = "viper")]
                        view! { <Initialized app_globals><crate::viper_sources::ViperSourcesOverview/></Initialized> }
                        #[cfg(not(feature = "viper"))]
                        NotFound
                    }
                    condition=opendut_user
                    fallback=LoadingSpinner
                    redirect_path=|| "/login"
                />
                <Route
                    path=path!("/viper_sources/:id")
                    view=move || {
                        #[cfg(feature = "viper")]
                        view! { <ConfiguratorRedirect/> }
                        #[cfg(not(feature = "viper"))]
                        NotFound
                    }
                />
                <Route
                    path=path!("/viper_sources/:id/configure")
                    view=move || {
                        #[cfg(feature = "viper")]
                        view! { <ConfiguratorRedirect/> }
                        #[cfg(not(feature = "viper"))]
                        NotFound
                    }
                />
                <ProtectedRoute
                    path=path!("/viper_sources/:id/configure/:tab")
                    view=move || {
                        #[cfg(feature = "viper")]
                        view! { <Initialized app_globals><crate::viper_sources::ViperSourceConfigurator/></Initialized> }
                        #[cfg(not(feature = "viper"))]
                        NotFound
                    }
                    condition=opendut_user
                    fallback=LoadingSpinner
                    redirect_path=|| "/login"
                />
                <ProtectedRoute
                    path=path!("/viper_tests")
                    view=move || {
                        #[cfg(feature = "viper")]
                        view! { <Initialized app_globals><crate::viper_tests::ViperTestsOverview/></Initialized> }
                        #[cfg(not(feature = "viper"))]
                        NotFound
                    }
                    condition=opendut_user
                    fallback=LoadingSpinner
                    redirect_path=|| "/login"
                />
                <Route
                    path=path!("/viper_tests/:id")
                    view=move || {
                        #[cfg(feature = "viper")]
                        view! { <ConfiguratorRedirect/> }
                        #[cfg(not(feature = "viper"))]
                        NotFound
                    }
                />
                <Route
                    path=path!("/viper_tests/:id/configure")
                    view=move || {
                        #[cfg(feature = "viper")]
                        view! { <ConfiguratorRedirect/> }
                        #[cfg(not(feature = "viper"))]
                        NotFound
                    }
                />
                <ProtectedRoute
                    path=path!("/viper_tests/:id/configure/:tab")
                    view=move || {
                        #[cfg(feature = "viper")]
                        view! { <Initialized app_globals><crate::viper_tests::ViperTestConfigurator/></Initialized> }
                        #[cfg(not(feature = "viper"))]
                        NotFound
                    }
                    condition=opendut_user
                    fallback=LoadingSpinner
                    redirect_path=|| "/login"
                />
                <ProtectedRoute
                    path=path!("/downloads")
                    view=move || view! { <Initialized app_globals><Downloads/></Initialized> }
                    condition=opendut_user
                    fallback=LoadingSpinner
                    redirect_path=|| "/login"
                />
                <ProtectedRoute
                    path=path!("/user")
                    view=move || view! { <Initialized app_globals><UserOverview/></Initialized> }
                    condition=opendut_user
                    fallback=LoadingSpinner
                    redirect_path=|| "/login"
                />
                <ProtectedRoute
                    path=path!("/about")
                    view=move || view! { <Initialized app_globals><AboutOverview/></Initialized> } //require Initialized to protect with authentication
                    condition=opendut_user
                    fallback=LoadingSpinner
                    redirect_path=|| "/login"
                />
                <Route
                    path=path!("/licenses")
                    view=LicensesOverview
                />
                <Route
                    path=path!("/error")
                    view=ErrorPage
                />
                <Route
                    path=path!("/login")
                    view=move || view!{ <LoginPage app_globals/> }
                />
                <Route
                    path=path!("/*any")
                    view=NotFound
                />
            </Routes>
        }
    }
    #[component]
    fn ConfiguratorRedirect() -> impl IntoView {
        let matched = leptos_router::hooks::use_matched().get_untracked();

        view! {
            <Redirect
                path=configurator_redirect_path(&matched)
                options=leptos_router::NavigateOptions {
                    replace: true,
                    ..Default::default()
                }
            />
        }
    }

    fn configurator_redirect_path(path: &str) -> String {
        let path = path.trim_end_matches('/');
        let path = path.strip_suffix("/configure").unwrap_or(path);
        format!("{path}/configure/general")
    }

    #[cfg(test)]
    mod tests {
        use super::configurator_redirect_path;

        #[test]
        fn configurator_routes_redirect_to_general_tab() {
            let routes = [
                ("/clusters/example", "/clusters/example/configure/general"),
                ("/clusters/example/", "/clusters/example/configure/general"),
                ("/clusters/example/configure", "/clusters/example/configure/general"),
                ("/clusters/example/configure/", "/clusters/example/configure/general"),

                ("/peers/example", "/peers/example/configure/general"),
                ("/peers/example/", "/peers/example/configure/general"),
                ("/peers/example/configure", "/peers/example/configure/general"),
                ("/peers/example/configure/", "/peers/example/configure/general"),
            ];

            for (route, expected) in routes {
                assert_eq!(configurator_redirect_path(route), expected);
            }
        }
    }
}

/// When using inside a closure in a view!-macro, you will need to call this function like this:
/// ```
/// use leptos_router::hooks::use_navigate();
/// use crate::routing::WellKnownRoutes;
///
/// let use_navigate = use_navigate(); //has to be outside the view
///
/// view! {
///     <button on:click=move |_| {
///         navigate_to(WellKnownRoutes::Dashboard, use_navigate.clone()); //has to be cloned due to being moved into the closure
///     }>"Dashboard"</button>
/// }
/// ```
pub fn navigate_to(route: WellKnownRoutes, use_navigate: impl Fn(&str, NavigateOptions) + Clone + 'static) {

    let base = {
        let location = location();
        Url::parse(location.origin()
            .expect("Origin of the current location should be valid.").as_str())
            .expect("Base url should be valid.")
    };

    let route = {
        let url = route.route(&base);
        let mut result = String::from(url.path());
        if let Some(query) = url.query() {
            result.push('?');
            result.push_str(query);
        }
        result
    };

    info!("Navigating to {}", route);

    request_animation_frame(move || {
        use_navigate(&route, Default::default());
    });
}

#[component]
fn NotFound() -> impl IntoView {
    view! {
        <BasePageContainer
            title="Not Found"
            breadcrumbs=Vec::new()
            controls=|| ()
        >
            <p class="subtitle">"The page you are looking for does not exist."</p>
        </BasePageContainer>
    }
}

mod url_encode {
    use opendut_model::cluster::ClusterId;
    use opendut_model::id::IllegalId;
    use opendut_model::peer::PeerId;

    pub trait UrlEncodable {
        fn url_encode(&self) -> String;
    }

    #[allow(unused)]
    pub trait UrlDecodable<T, E> {
        fn url_decode(encoded: &str) -> Result<T, E>;
    }

    impl UrlEncodable for ClusterId {
        fn url_encode(&self) -> String {
            self.to_string()
        }
    }

    impl UrlDecodable<ClusterId, IllegalId<ClusterId>> for ClusterId {
        fn url_decode(encoded: &str) -> Result<ClusterId, IllegalId<ClusterId>> {
            ClusterId::try_from(encoded)
        }
    }

    impl UrlEncodable for PeerId {
        fn url_encode(&self) -> String {
            self.to_string()
        }
    }

    impl UrlDecodable<PeerId, IllegalId<PeerId>> for PeerId {
        fn url_decode(encoded: &str) -> Result<PeerId, IllegalId<PeerId>> {
            PeerId::try_from(encoded)
        }
    }

    #[cfg(feature = "viper")]
    impl UrlEncodable for opendut_model::viper::ViperSourceId {
        fn url_encode(&self) -> String {
            self.to_string()
        }
    }

    #[cfg(feature = "viper")]
    impl UrlEncodable for opendut_model::viper::ViperTestId {
        fn url_encode(&self) -> String {
            self.to_string()
        }
    }
}
