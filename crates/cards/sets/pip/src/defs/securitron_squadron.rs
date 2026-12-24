use crate::helpers::*;
use crate::ids::SECURITRON_SQUADRON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;

// Securitron Squadron: Squad {3} (As an additional cost to cast this spell, you may pay {3} any number of times. When this creature enters, create that many tokens that are copies of it.)
// Vigilance
// Whenever a creature token you control enters, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SECURITRON_SQUADRON,
        "Securitron Squadron",
        "{1}{W}",
        &["Robot"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .squad("{3}")
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().token(true)),
            vec![],
            plus_one_counter(Objects::Triggering),
        )
        .with_text("Whenever a creature token you control enters, put a +1/+1 counter on it."),
    )
}
