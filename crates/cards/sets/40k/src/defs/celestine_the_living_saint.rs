use crate::helpers::*;
use crate::ids::CELESTINE_THE_LIVING_SAINT;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Lifelink},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Celestine, the Living Saint: Flying, lifelink
// Healing Tears — At the beginning of your end step, return target creature card with mana value X or less from your graveyard to the battlefield, where X is the amount of life you gained this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CELESTINE_THE_LIVING_SAINT,
        "Celestine, the Living Saint",
        "{4}{W}",
        &["Human", "Warrior"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Flying, Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard()
                    .max_mana_value_amount(Amount::life_gained_this_turn()),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("Healing Tears — At the beginning of your end step, return target creature card with mana value X or less from your graveyard to the battlefield, where X is the amount of life you gained this turn."),
    )
}
