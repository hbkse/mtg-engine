use crate::helpers::*;
use crate::ids::MARKOV_BARON;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Markov Baron: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Lifelink
// Other Vampires you control get +1/+1.
// Madness {2}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARKOV_BARON,
        "Markov Baron",
        "{2}{B}",
        &["Vampire", "Noble"],
        2,
        2,
    )
    .with_keywords(&[Convoke, Lifelink])
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .you_control()
            .other()
            .subtype("Vampire"),
        1,
        1,
    ))
    // Rules 702.35a-b; convoke applies to the madness cost (702.51a).
    .with_ability(Ability::madness("{2}{B}"))
}
