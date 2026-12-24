use crate::helpers::*;
use crate::ids::BLOODSOAKED_CHAMPION;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Bloodsoaked Champion: This creature can't block.
// Raid — {1}{B}: Return this card from your graveyard to the battlefield. Activate only if you attacked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODSOAKED_CHAMPION,
        "Bloodsoaked Champion",
        "{B}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(graveyard_ability(
        vec![mana("{1}{B}")],
        Effect::put_onto_battlefield(Objects::This),
        Some(Condition::you_attacked_this_turn()),
        "Raid — {1}{B}: Return this card from your graveyard to the battlefield. Activate only if you attacked this turn.",
    ))
}
