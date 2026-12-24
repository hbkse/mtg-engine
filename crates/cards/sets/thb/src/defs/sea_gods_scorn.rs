use crate::ids::SEA_GODS_SCORN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sea God's Scorn: Return up to three target creatures and/or enchantments to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEA_GODS_SCORN, "Sea God's Scorn", "{4}{U}{U}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Enchantment]),
            )
            .up_to(Amount::Fixed(3)),
        ],
        Effect::ReturnToHand(Objects::EachTarget),
    )
}
