use crate::helpers::*;
use crate::ids::OLTEC_CLOUD_GUARD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Oltec Cloud Guard: Flying
// When this creature enters, create a 1/1 colorless Gnome artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OLTEC_CLOUD_GUARD,
        "Oltec Cloud Guard",
        "{3}{W}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("lci", token_ids::GNOME), 1)).with_text(
            "When this creature enters, create a 1/1 colorless Gnome artifact creature token.",
        ),
    )
}
