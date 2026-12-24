use crate::ids::BROKEN_FALL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Broken Fall: Return this enchantment to its owner's hand: Regenerate target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BROKEN_FALL, "Broken Fall", "{2}{G}").with_ability(
        Ability::activated(
            vec![Cost::ReturnThisToHand],
            vec![TargetSpec::creature()],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("Return this enchantment to its owner's hand: Regenerate target creature."),
    )
}
