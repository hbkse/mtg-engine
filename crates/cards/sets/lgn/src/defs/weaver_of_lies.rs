use crate::helpers::*;
use crate::ids::WEAVER_OF_LIES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Weaver of Lies: Morph {4}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, turn any number of target creatures with morph abilities other than this creature face down.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEAVER_OF_LIES,
        "Weaver of Lies",
        "{5}{U}{U}",
        &["Beast"],
        4,
        4,
    )
    .with_ability(Ability::morph("{4}{U}"))
    .with_ability(when_turned_face_up(
        vec![
            TargetSpec::object(
                ObjectFilter::creature()
                    .other()
                    .with_keyword_ability(KeywordAbility::Morph, true),
            )
            .any_number(),
        ],
        Effect::TurnFaceDown(Objects::EachTarget),
        "When this creature is turned face up, turn any number of target creatures with morph abilities other than this creature face down.",
    ))
}
