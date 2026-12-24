use crate::ids::FIEND_HUNTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fiend Hunter: When this creature enters, you may exile another target creature. When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIEND_HUNTER,
        "Fiend Hunter",
        "{1}{W}{W}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().other()],
            Effect::Optional {
                effect: Box::new(Effect::ExileWithSource(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may exile another target creature."),
    )
    // Rule 607.2a: linked to the ability above.
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::ExiledWithThis,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control."),
    )
}
