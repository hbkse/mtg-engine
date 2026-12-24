use crate::ids::WIPE_AWAY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wipe Away: Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// Return target permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WIPE_AWAY, "Wipe Away", "{1}{U}{U}")
        .with_keywords(&[Keyword::SplitSecond])
        .spell(
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
