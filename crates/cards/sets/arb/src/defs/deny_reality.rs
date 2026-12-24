use crate::ids::DENY_REALITY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deny Reality: Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
// Return target permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DENY_REALITY, "Deny Reality", "{3}{U}{B}")
        .with_ability(Ability::cascade())
        .spell(
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
