use crate::helpers::*;
use crate::ids::SIDAR_KONDO_OF_JAMURAA;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sidar Kondo of Jamuraa: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// Creatures your opponents control without flying or reach can't block creatures with power 2 or less.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIDAR_KONDO_OF_JAMURAA,
        "Sidar Kondo of Jamuraa",
        "{2}{G}{W}",
        &["Human", "Knight"],
        2,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .with_ability(Ability::flanking())
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: opponents_creatures()
            .without_keyword(Keyword::Flying)
            .without_keyword(Keyword::Reach),
        restriction: Restriction::CantBlockCreatures(ObjectFilter::creature().max_power(2)),
    }))
}
