use crate::ids::JEERING_HOMUNCULUS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Jeering Homunculus: When this creature enters, you may goad target creature. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JEERING_HOMUNCULUS,
        "Jeering Homunculus",
        "{1}{U}",
        &["Homunculus"],
        0,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::goad(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may goad target creature."),
    )
}
