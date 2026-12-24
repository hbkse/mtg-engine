use crate::helpers::*;
use crate::ids::BROTHERHOODS_END;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Brotherhood's End: Choose one —
// • Brotherhood's End deals 3 damage to each creature and each planeswalker.
// • Destroy all artifacts with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BROTHERHOODS_END, "Brotherhood's End", "{1}{R}{R}").modal(vec![
        (
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(creature_or_planeswalker()),
                amount: Amount::Fixed(3),
            },
        ),
        (
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .max_mana_value(3),
            )),
        ),
    ])
}
