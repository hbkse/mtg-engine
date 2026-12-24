use crate::ids::GORILLA_BERSERKERS;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Gorilla Berserkers: Trample; rampage 2 (Whenever this creature becomes blocked, it gets +2/+2 until end of turn for each creature blocking it beyond the first.)
// This creature can't be blocked except by three or more creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GORILLA_BERSERKERS,
        "Gorilla Berserkers",
        "{3}{G}{G}",
        &["Ape", "Berserker"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::rampage(2))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MinBlockers(3),
    }))
}
