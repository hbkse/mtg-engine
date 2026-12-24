use crate::helpers::*;
use crate::ids::DIVINING_DUELIST;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Divining Duelist: Flash When this creature enters, choose one — • Tap target creature. • Untap target creature. • Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIVINING_DUELIST,
        "Divining Duelist",
        "{2}{U}",
        &["Merfolk", "Wizard"],
        3,
        2,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::creature()],
                    Effect::Tap(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::creature()],
                    Effect::Untap(Objects::Target(0)),
                ),
                (vec![], loot()),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —"),
    )
}
