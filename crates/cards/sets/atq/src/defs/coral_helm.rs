use crate::helpers::*;
use crate::ids::CORAL_HELM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Coral Helm: {3}, Discard a card at random: Target creature gets +2/+2
// until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CORAL_HELM, "Coral Helm", "{3}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::DiscardAtRandom],
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 2),
        )
        .with_text("{3}, Discard a card at random: Target creature gets +2/+2 until end of turn."),
    )
}
