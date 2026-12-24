use crate::helpers::*;
use crate::ids::DEATHLESS_PILOT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Deathless Pilot: This creature saddles Mounts and crews Vehicles as though its power were 2 greater.
// {3}{B}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHLESS_PILOT,
        "Deathless Pilot",
        "{1}{B}",
        &["Zombie", "Pilot"],
        2,
        2,
    )
    .with_ability(Ability::Static(
        StaticAbility::crews_and_saddles_as_though_power_greater(ObjectFilter::attached_self(), 2),
    ))
    .with_ability(graveyard_ability(
        vec![mana("{3}{B}")],
        Effect::ReturnToHand(Objects::This),
        None,
        "{3}{B}: Return this card from your graveyard to your hand.",
    ))
}
