use crate::helpers::*;
use crate::ids::LIGHTNING_MARE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Lightning Mare: This spell can't be countered.
// This creature can't be blocked by blue creatures.
// {1}{R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTNING_MARE,
        "Lightning Mare",
        "{R}{R}",
        &["Elemental", "Horse"],
        3,
        1,
    )
    // Rule 101.2: it can't be countered.
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    // Rule 509.1b: a restriction on blocking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().color(Color::Blue)),
    }))
    .with_ability(
        Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{1}{R}: This creature gets +1/+0 until end of turn."),
    )
}
