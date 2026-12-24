use crate::ids::SHATTER_THE_SOURCE;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shatter the Source: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Choose one —
// • Shatter the Source deals 6 damage to target creature, planeswalker, or battle.
// • Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHATTER_THE_SOURCE, "Shatter the Source", "{5}{R}")
        .with_keywords(&[Convoke])
        .modal(vec![
            (
                vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
                    CardType::Creature,
                    CardType::Planeswalker,
                    CardType::Battle,
                ]))],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(6),
                },
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
        ])
}
