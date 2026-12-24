use crate::helpers::*;
use crate::ids::DRIVER_OF_THE_DEAD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Driver of the Dead: When this creature dies, return target creature card with mana value 2 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRIVER_OF_THE_DEAD,
        "Driver of the Dead",
        "{3}{B}",
        &["Vampire"],
        3,
        2,
    )
    .with_ability(Ability::triggered(
        Trigger::this_dies(),
        vec![TargetSpec::object(
            creature_card_in_your_graveyard().max_mana_value(2),
        )],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    ).with_text("When this creature dies, return target creature card with mana value 2 or less from your graveyard to the battlefield."))
}
