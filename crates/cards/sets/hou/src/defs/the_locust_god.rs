use crate::helpers::*;
use crate::ids::THE_LOCUST_GOD;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;

// The Locust God: Flying
// Whenever you draw a card, create a 1/1 blue and red Insect creature token with flying and haste.
// {2}{U}{R}: Draw a card, then discard a card.
// When The Locust God dies, return it to its owner's hand at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_LOCUST_GOD, "The Locust God", "{4}{U}{R}", &["God"], 4, 4).legendary().with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::drew(Who::You)),
            vec![],
            Effect::create_tokens(token("hou", token_ids::INSECT_1_1_BLUE_RED), 1),
        )
        .with_text("Whenever you draw a card, create a 1/1 blue and red Insect creature token with flying and haste."),
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{U}{R}")], vec![], loot())
            .with_text("{2}{U}{R}: Draw a card, then discard a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            at_next_end_step(Effect::ReturnToHand(Objects::Triggering)),
        )
        .with_text("When The Locust God dies, return it to its owner's hand at the beginning of the next end step."),
    )
}
