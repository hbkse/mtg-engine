use crate::helpers::*;
use crate::ids::KIORAS_DISMISSAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kiora's Dismissal: Strive — This spell costs {U} more to cast for each target beyond the first.
// Return any number of target enchantments to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KIORAS_DISMISSAL, "Kiora's Dismissal", "{U}")
        // Rule 601.2f: determined with the chosen targets.
        .with_ability(Ability::CostsMoreMana {
            mana: cost("{U}"),
            times: Amount::Plus(Box::new(Amount::TargetsChosen), -1),
        })
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Enchantment))
                    .any_number(),
            ],
            Effect::ReturnToHand(Objects::EachTarget),
        )
}
