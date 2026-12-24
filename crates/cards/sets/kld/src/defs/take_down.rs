use crate::ids::TAKE_DOWN;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Take Down: Choose one —
// • Take Down deals 4 damage to target creature with flying.
// • Take Down deals 1 damage to each creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TAKE_DOWN, "Take Down", "{G}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Flying),
            )],
            Effect::damage(4, 0),
        ),
        (
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().with_keyword(Flying)),
                amount: Amount::Fixed(1),
            },
        ),
    ])
}
