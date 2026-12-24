use crate::ids::SPLATTER_TECHNIQUE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Splatter Technique: Choose one —
// • Draw four cards.
// • Splatter Technique deals 4 damage to each creature and planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPLATTER_TECHNIQUE, "Splatter Technique", "{1}{U}{U}{R}{R}").modal(
        vec![
            (vec![], Effect::draw(4)),
            (
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(
                        ObjectFilter::permanent().any_type(&[Creature, Planeswalker]),
                    ),
                    amount: Amount::Fixed(4),
                },
            ),
        ],
    )
}
