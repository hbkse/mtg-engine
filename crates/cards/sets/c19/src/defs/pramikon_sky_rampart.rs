use crate::ids::PRAMIKON_SKY_RAMPART;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Pramikon, Sky Rampart: Flying, defender
// As Pramikon enters, choose left or right.
// Each player may attack only the nearest opponent in the chosen direction and planeswalkers controlled by that opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRAMIKON_SKY_RAMPART,
        "Pramikon, Sky Rampart",
        "{U}{R}{W}",
        &["Wall"],
        1,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Defender])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Direction))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature(),
        restriction: Restriction::AttacksOnlyInChosenDirection,
    }))
}
