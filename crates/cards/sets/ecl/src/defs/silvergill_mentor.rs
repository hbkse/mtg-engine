use crate::helpers::*;
use crate::ids::SILVERGILL_MENTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Silvergill Mentor: As an additional cost to cast this spell, behold a Merfolk or pay {2}. (To behold a Merfolk, choose a Merfolk you control or reveal a Merfolk card from your hand.)
// When this creature enters, create a 1/1 white and blue Merfolk creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVERGILL_MENTOR,
        "Silvergill Mentor",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        2,
        1,
    )
    .with_ability(Ability::AdditionalCost(Cost::BeholdOrPay {
        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Merfolk"),
        mana: cost("{2}"),
    }))
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("ecl", token_ids::MERFOLK_1_1_WHITE_BLUE),
            1,
        ))
        .with_text(
            "When this creature enters, create a 1/1 white and blue Merfolk creature token.",
        ),
    )
}
