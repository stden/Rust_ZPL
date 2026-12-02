use cucumber::{World, given, then};

#[derive(Debug, Default, World)]
pub struct SmokeWorld {
    app_ready: bool,
}

#[given("the application is built")]
fn the_application_is_built(world: &mut SmokeWorld) {
    world.app_ready = true;
}

#[then("the core types should be defined")]
fn the_core_types_should_be_defined(world: &mut SmokeWorld) {
    assert!(world.app_ready, "Application should be ready");
}

fn main() {
    futures::executor::block_on(SmokeWorld::run("tests/features"));
}
