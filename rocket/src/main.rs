pub mod users;
use crate::users::user::infrastructure::controller::create::implementation::user_creator_controller_impl::create_user;
use crate::users::user::infrastructure::controller::find::implementation::user_finder_controller_impl::get_all_users;
use crate::users::user::infrastructure::controller::find::implementation::user_finder_controller_impl::get_one_user;
use crate::users::user::infrastructure::controller::find::implementation::user_finder_controller_impl::get_user_by_username_or_email;
use crate::users::user::infrastructure::persistence::repositories::implementation::in_memory::store::{
    new_shared_user_store, SharedUserStore,
};
use users::user::{
    application::{
        create::implementation::UserCreatorServiceImpl,
        find::implementation::UserFinderServiceImpl,
    },
    infrastructure::{
        controller::{
            create::{implementation::UserCreatorControllerImpl, UserCreatorController},
            find::{implementation::UserFinderControllerImpl, UserFinderController},
        },
        persistence::repositories::implementation::in_memory::{
            create::UserCreatorRepositoryInMemoryImpl, find::UserFinderRepositoryInMemoryImpl,
        },
    },
};

#[macro_use]
extern crate rocket;

#[launch]
fn rocket() -> _ {
    let store = new_shared_user_store();

    rocket::build()
        .manage(get_user_finder_controller(store.clone()))
        .manage(get_user_creator_controller(store))
        .mount(
            "/",
            routes![
                get_all_users,
                get_one_user,
                get_user_by_username_or_email,
                create_user
            ],
        )
}

fn get_user_finder_controller(store: SharedUserStore) -> Box<dyn UserFinderController> {
    let repository = UserFinderRepositoryInMemoryImpl { store };
    let service = UserFinderServiceImpl { repository };
    Box::new(UserFinderControllerImpl { service })
}

fn get_user_creator_controller(store: SharedUserStore) -> Box<dyn UserCreatorController> {
    let repository = UserCreatorRepositoryInMemoryImpl { store };
    let service = UserCreatorServiceImpl { repository };
    Box::new(UserCreatorControllerImpl { service })
}
