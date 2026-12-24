use crate::ids::STERN_DISMISSAL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stern Dismissal: Return target creature or enchantment an opponent controls to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STERN_DISMISSAL, "Stern Dismissal", "{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .any_type(&[CardType::Creature, CardType::Enchantment])
                .opponent_controls(),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
