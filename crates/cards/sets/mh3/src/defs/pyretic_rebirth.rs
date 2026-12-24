use crate::ids::PYRETIC_REBIRTH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pyretic Rebirth: Return target artifact or creature card from your graveyard to your hand. Pyretic Rebirth deals damage equal to that card's mana value to up to one target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PYRETIC_REBIRTH, "Pyretic Rebirth", "{2}{B}{R}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[CardType::Artifact, CardType::Creature]),
            ),
            TargetSpec::creature_or_planeswalker().optional(),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)).named("returned"),
            // No card returned, no damage (ruling).
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(1),
                amount: Amount::Quantity {
                    of: Objects::named("returned"),
                    what: Quantity::ManaValue,
                },
            },
        ]),
    )
}
