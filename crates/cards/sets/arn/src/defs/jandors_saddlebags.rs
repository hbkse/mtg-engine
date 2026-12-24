use crate::helpers::*;
use crate::ids::JANDORS_SADDLEBAGS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Jandor's Saddlebags: {3}, {T}: Untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JANDORS_SADDLEBAGS, "Jandor's Saddlebags", "{2}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{3}, {T}: Untap target creature."),
    )
}
