use crate::helpers::*;
use crate::ids::EBON_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Ebon Dragon: Flying
// When this creature enters, you may have target opponent discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EBON_DRAGON, "Ebon Dragon", "{5}{B}{B}", &["Dragon"], 5, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                Effect::Optional {
                    effect: Box::new(discard_for(1, PlayerRef::Target(0))),
                },
            )
            .with_text("When this creature enters, you may have target opponent discard a card."),
        )
}
