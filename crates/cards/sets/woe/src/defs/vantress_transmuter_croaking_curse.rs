use crate::helpers::*;
use crate::ids::VANTRESS_TRANSMUTER_CROAKING_CURSE;
use crate::token_ids::CURSED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Vantress Transmuter: (no rules text)
// // Croaking Curse: Tap target creature. Create a Cursed Role token attached to it. (Enchanted creature is 1/1.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VANTRESS_TRANSMUTER_CROAKING_CURSE,
        "Vantress Transmuter",
        "{3}{U}",
        &["Human", "Wizard"],
        3,
        4,
    )
    .with_adventure(
        CardDefinition::sorcery(
            VANTRESS_TRANSMUTER_CROAKING_CURSE,
            "Croaking Curse",
            "{1}{U}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                create_role(CURSED, Objects::Target(0)),
            ]),
        ),
    )
}
