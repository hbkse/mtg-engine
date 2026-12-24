use crate::helpers::*;
use crate::ids::FELL_SPECTER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Fell Specter: Flying
// When this creature enters, target opponent discards a card.
// Whenever an opponent discards a card, that player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FELL_SPECTER, "Fell Specter", "{3}{B}", &["Specter"], 1, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                discard_for(1, PlayerRef::Target(0)),
            )
            .with_text("When this creature enters, target opponent discards a card."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::discards(Who::Opponent),
                vec![],
                lose(2, PlayerRef::Triggering),
            )
            .with_text("Whenever an opponent discards a card, that player loses 2 life."),
        )
}
