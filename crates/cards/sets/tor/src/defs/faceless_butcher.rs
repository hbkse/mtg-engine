use crate::ids::FACELESS_BUTCHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Faceless Butcher: When this creature enters, exile another target creature.
// When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FACELESS_BUTCHER,
        "Faceless Butcher",
        "{2}{B}{B}",
        &["Nightmare", "Horror"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().other()],
            Effect::ExileWithSource(Objects::Target(0)),
        )
        .with_text("When this creature enters, exile another target creature."),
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
