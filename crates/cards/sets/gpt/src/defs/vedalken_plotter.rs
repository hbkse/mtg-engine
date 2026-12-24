use crate::ids::VEDALKEN_PLOTTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vedalken Plotter: When this creature enters, exchange control of target land you control and target land an opponent controls.
pub fn card() -> CardDefinition {
    let land = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(
        VEDALKEN_PLOTTER,
        "Vedalken Plotter",
        "{2}{U}",
        &["Vedalken", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(land().you_control()),
                TargetSpec::object(land().opponent_controls()),
            ],
            Effect::ExchangeControl {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        )
        .with_text("When this creature enters, exchange control of target land you control and target land an opponent controls."),
    )
}
