use crate::helpers::*;
use crate::ids::HARRIER_STRIX;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Harrier Strix: Flying
// When this creature enters, tap target permanent.
// {2}{U}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HARRIER_STRIX, "Harrier Strix", "{U}", &["Bird"], 1, 1)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::permanent()],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("When this creature enters, tap target permanent."),
        )
        .with_ability(
            Ability::activated(vec![mana("{2}{U}")], vec![], loot())
                .with_text("{2}{U}: Draw a card, then discard a card."),
        )
}
