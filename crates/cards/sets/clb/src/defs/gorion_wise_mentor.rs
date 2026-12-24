use crate::helpers::*;
use crate::ids::GORION_WISE_MENTOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gorion, Wise Mentor: Vigilance
// Whenever you cast an Adventure spell, you may copy it. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GORION_WISE_MENTOR, "Gorion, Wise Mentor", "{G}{W}{U}", &["Human", "Wizard"], 3, 4)
        .legendary()
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                // Only one cast as an Adventure (the card's ruling).
                Trigger::you_cast(ObjectFilter::spell().subtype("Adventure")),
                vec![],
                may(Effect::copy_spell(Objects::Triggering)),
            )
            .with_text("Whenever you cast an Adventure spell, you may copy it. You may choose new targets for the copy."),
        )
}
