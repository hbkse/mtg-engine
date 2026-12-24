use crate::ids::FULMINOUS_FORTE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fulminous Forte: Choose one — • Fulminous Forte deals 1 damage to each creature and planeswalker your opponents control. • Fulminous Forte deals 5 damage to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FULMINOUS_FORTE, "Fulminous Forte", "{2}{R}").modal(vec![
        (
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Creature, CardType::Planeswalker])
                        .opponent_controls(),
                ),
                amount: Amount::Fixed(1),
            },
        ),
        (
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::damage(5, 0),
        ),
    ])
}
