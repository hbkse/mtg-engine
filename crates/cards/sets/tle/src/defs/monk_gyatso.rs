use crate::helpers::*;
use crate::ids::MONK_GYATSO;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Monk Gyatso: Whenever another creature you control becomes the target of a spell or ability, you may airbend that creature. (Exile it. While it's exiled, its owner may cast it for {2} rather than its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MONK_GYATSO,
        "Monk Gyatso",
        "{3}{W}",
        &["Human", "Monk"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::targeted(creatures_you_control().other(), Who::Any),
            vec![],
            // The creature is what the spell or ability targeted (608.2k).
            Effect::Optional {
                effect: Box::new(Effect::airbend(Objects::TriggeringOther)),
            },
        )
        .with_text("Whenever another creature you control becomes the target of a spell or ability, you may airbend that creature. (Exile it. While it's exiled, its owner may cast it for {2} rather than its mana cost.)"),
    )
}
