use crate::helpers::*;
use crate::ids::ADMONITION_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Admonition Angel: Flying
// Landfall — Whenever a land you control enters, you may exile target nonland permanent other than this creature.
// When this creature leaves the battlefield, return all cards exiled with it to the battlefield under their owners' control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADMONITION_ANGEL,
        "Admonition Angel",
        "{3}{W}{W}{W}",
        &["Angel"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![TargetSpec::object(nonland_permanent().other())],
            Effect::Optional {
                effect: Box::new(Effect::ExileWithSource(Objects::Target(0))),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, you may exile target nonland permanent other than this creature."),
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
        .with_text("When this creature leaves the battlefield, return all cards exiled with it to the battlefield under their owners' control."),
    )
}
