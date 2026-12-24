use crate::helpers::*;
use crate::ids::PLAGUE_MARE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Plague Mare: This creature can't be blocked by white creatures.
// When this creature enters, creatures your opponents control get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLAGUE_MARE,
        "Plague Mare",
        "{1}{B}{B}",
        &["Nightmare", "Horse"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().color(Color::White)),
    }))
    .with_ability(
        Ability::when_enters(Effect::Pump {
            what: Objects::Matching(opponents_creatures()),
            power: Amount::Fixed(-1),
            toughness: Amount::Fixed(-1),
        })
        .with_text(
            "When this creature enters, creatures your opponents control get -1/-1 until end of turn.",
        ),
    )
}
