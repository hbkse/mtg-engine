use crate::helpers::*;
use crate::ids::FRANTIC_FIREBOLT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Frantic Firebolt: Frantic Firebolt deals X damage to target creature, where X is 2 plus the number of cards in your graveyard that are instant cards, sorcery cards, and/or have an Adventure.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    let counted = ObjectFilter::card_in_graveyard().you_own().any_of(vec![
        any().any_type(&[CardType::Instant, CardType::Sorcery]),
        // Rule 716.2a.
        any().with_adventure(),
    ]);
    CardDefinition::instant(FRANTIC_FIREBOLT, "Frantic Firebolt", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Plus(Box::new(count(counted)), 2),
        },
    )
}
