use crate::helpers::*;
use crate::ids::GRIXIS_BATTLEMAGE;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Grixis Battlemage: {U}, {T}: Draw a card, then discard a card.
// {R}, {T}: Target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRIXIS_BATTLEMAGE,
        "Grixis Battlemage",
        "{2}{B}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{U}"), Cost::Tap], vec![], loot())
            .with_text("{U}, {T}: Draw a card, then discard a card."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("{R}, {T}: Target creature can't block this turn."),
    )
}
