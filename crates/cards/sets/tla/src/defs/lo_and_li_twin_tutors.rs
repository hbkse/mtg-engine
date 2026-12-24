use crate::ids::LO_AND_LI_TWIN_TUTORS;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Lo and Li, Twin Tutors: When Lo and Li enter, search your library for a Lesson or Noble card, reveal it, put it into your hand, then shuffle.
// Noble creatures you control and Lesson spells you control have lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LO_AND_LI_TWIN_TUTORS,
        "Lo and Li, Twin Tutors",
        "{4}{B}",
        &["Human", "Advisor"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::search_library(ObjectFilter::card_in_library() .subtype("Lesson") .subtype("Noble"), 1, CardDestination::Hand))
        .with_text("When Lo and Li enter, search your library for a Lesson or Noble card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature().subtype("Noble").you_control(),
        Lifelink,
    ))
    .with_ability(Ability::grant(
        ObjectFilter::spell().subtype("Lesson").you_control(),
        Lifelink,
    ))
}
