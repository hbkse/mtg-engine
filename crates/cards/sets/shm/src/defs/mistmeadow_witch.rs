use crate::helpers::*;
use crate::ids::MISTMEADOW_WITCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mistmeadow Witch: {2}{W}{U}: Exile target creature. Return that card to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTMEADOW_WITCH,
        "Mistmeadow Witch",
        "{1}{W/U}",
        &["Kithkin", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}{U}")],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rule 603.7c: the card the previous instruction exiled.
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }),
            ]),
        )
        .with_text("{2}{W}{U}: Exile target creature. Return that card to the battlefield under its owner's control at the beginning of the next end step."),
    )
}
