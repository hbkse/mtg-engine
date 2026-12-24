use crate::ids::CAPTAIN_MAR_VELL_SPACE_BORN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Captain Mar-Vell, Space-Born: Flying, vigilance
// Cosmic Awareness — As long as an opponent has cast a spell this turn, you may cast spells as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_MAR_VELL_SPACE_BORN,
        "Captain Mar-Vell, Space-Born",
        "{4}{W}",
        &["Kree", "Soldier", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(Ability::as_long_as(
        Condition::happened_this_turn(EventFilter::new(EventKind::SpellCast).by(Who::Opponent)),
        StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::spell(),
        },
    ))
}
