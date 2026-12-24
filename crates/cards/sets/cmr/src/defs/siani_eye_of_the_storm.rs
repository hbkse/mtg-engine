use crate::helpers::*;
use crate::ids::SIANI_EYE_OF_THE_STORM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Siani, Eye of the Storm: Flying
// Whenever Siani attacks, scry X, where X is the number of attacking creatures with flying.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIANI_EYE_OF_THE_STORM,
        "Siani, Eye of the Storm",
        "{3}{U}",
        &["Djinn", "Monk"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::scry(count(
                ObjectFilter::creature()
                    .attacking()
                    .with_keyword(Keyword::Flying),
            )),
        )
        .with_text("Whenever Siani attacks, scry X, where X is the number of attacking creatures with flying."),
    )
}
