use crate::ids::PRISMARI_CHARM;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Prismari Charm: Choose one —
// • Surveil 2, then draw a card.
// • Prismari Charm deals 1 damage to each of one or two targets.
// • Return target nonland permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PRISMARI_CHARM, "Prismari Charm", "{U}{R}").modal(vec![
        (
            vec![],
            Effect::seq(vec![Effect::surveil(2), Effect::draw(1)]),
        ),
        (
            vec![
                TargetSpec::any_target(),
                TargetSpec::any_target().optional(),
            ],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Fixed(1),
            },
        ),
        (
            vec![TargetSpec::object(ObjectFilter::permanent().not_type(Land))],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    ])
}
