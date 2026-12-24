use crate::helpers::*;
use crate::ids::ARCHANGEL_OF_STRIFE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Archangel of Strife: Flying
// As this creature enters, each player chooses war or peace.
// Creatures controlled by players who chose war get +3/+0.
// Creatures controlled by players who chose peace get +0/+3.
pub fn card() -> CardDefinition {
    let players_who_chose =
        |word| ObjectFilter::creature().controlled_by(ControllerFilter::ChoseWord(word));
    CardDefinition::creature(
        ARCHANGEL_OF_STRIFE,
        "Archangel of Strife",
        "{5}{W}{W}",
        &["Angel"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::WordOfEachPlayer))
    .with_ability(Ability::anthem(players_who_chose(0), 3, 0))
    .with_ability(Ability::anthem(players_who_chose(1), 0, 3))
}
