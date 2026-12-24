use crate::helpers::*;
use crate::ids::VOLO_ITINERANT_SCHOLAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Volo, Itinerant Scholar: When Volo enters, create Volo's Journal, a legendary colorless Book artifact token with hexproof and "Whenever you cast a creature spell, note one of its creature types that hasn't been noted for Volo's Journal."
// {2}, {T}: Draw a card for each creature type noted for target permanent you control named Volo's Journal.
// Choose a Background
pub fn card() -> CardDefinition {
    CardDefinition::creature(VOLO_ITINERANT_SCHOLAR, "Volo, Itinerant Scholar", "{2}{U}", &["Human", "Wizard"], 2, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("clb", token_ids::VOLOS_JOURNAL), 1),
            )
            .with_text("When Volo enters, create Volo's Journal, a legendary colorless Book artifact token with hexproof and \"Whenever you cast a creature spell, note one of its creature types that hasn't been noted for Volo's Journal.\""),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(cost("{2}")), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .you_control()
                        .named("Volo's Journal"),
                )],
                // Rule 607.2e.
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::NotedCreatureTypes,
                    },
                },
            )
            .with_text("{2}, {T}: Draw a card for each creature type noted for target permanent you control named Volo's Journal."),
        )
        .with_keywords(&[Keyword::ChooseABackground])
}
