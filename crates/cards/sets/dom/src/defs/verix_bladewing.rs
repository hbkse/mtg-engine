use crate::helpers::*;
use crate::ids::VERIX_BLADEWING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Verix Bladewing: Kicker {3} (You may pay an additional {3} as you cast this spell.)
// Flying
// When Verix Bladewing enters, if it was kicked, create Karox Bladewing, a legendary 4/4 red Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VERIX_BLADEWING,
        "Verix Bladewing",
        "{2}{R}{R}",
        &["Dragon"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::kicker("{3}"))
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            Effect::create_tokens(token("dom", token_ids::KAROX_BLADEWING), 1),
        )
        .with_text("When Verix Bladewing enters, if it was kicked, create Karox Bladewing, a legendary 4/4 red Dragon creature token with flying."),
    )
}
