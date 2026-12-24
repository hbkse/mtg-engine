use crate::helpers::*;
use crate::ids::ABYSSAL_HORROR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Abyssal Horror: Flying
// When this creature enters, target player discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABYSSAL_HORROR,
        "Abyssal Horror",
        "{4}{B}{B}",
        &["Horror"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            discard_for(2, PlayerRef::Target(0)),
        )
        .with_text("When this creature enters, target player discards two cards."),
    )
}
