pub mod users;
use users::user::{infrastructure::{persistence::repositories::implementation::stub::{find::UserFinderRepositoryStubImpl, create::UserCreatorRepositoryStubImpl}, controller::{find::{UserFinderController, implementation::UserFinderControllerImpl}, create::{UserCreatorController, implementation::UserCreatorControllerImpl}}}, application::{find::implementation::UserFinderServiceImpl, create::implementation::UserCreatorServiceImpl}};
use crate::users::user::infrastructure::controller::find::implementation::user_finder_controller_impl::get_all_users;
use crate::users::user::infrastructure::controller::find::implementation::user_finder_controller_impl::get_one_user;
use crate::users::user::infrastructure::controller::find::implementation::user_finder_controller_impl::get_user_by_username_or_email;
use crate::users::user::infrastructure::controller::create::implementation::user_creator_controller_impl::create_user;

#[macro_use]
extern crate rocket;

#[launch]
fn rocket() -> _ {
    rocket::build()
        .manage(get_user_finder_controller())
        .manage(get_user_creator_controller())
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

fn get_user_finder_controller() -> Box<dyn UserFinderController> {
    let repository = UserFinderRepositoryStubImpl {};
    let service = UserFinderServiceImpl { repository };
    Box::new(UserFinderControllerImpl { service })
}

fn get_user_creator_controller() -> Box<dyn UserCreatorController> {
    let repository = UserCreatorRepositoryStubImpl {};
    let service = UserCreatorServiceImpl { repository };
    Box::new(UserCreatorControllerImpl { service })
}
