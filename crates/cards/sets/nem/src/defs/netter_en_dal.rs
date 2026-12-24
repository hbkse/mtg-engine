use crate::helpers::*;
use crate::ids::NETTER_EN_DAL;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Netter en-Dal: {W}, {T}, Discard a card: Target creature can't attack this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NETTER_EN_DAL,
        "Netter en-Dal",
        "{W}",
        &["Human", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantAttack),
        )
        .with_text("{W}, {T}, Discard a card: Target creature can't attack this turn."),
    )
}
