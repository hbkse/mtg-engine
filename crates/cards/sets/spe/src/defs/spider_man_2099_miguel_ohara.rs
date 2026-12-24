use crate::helpers::*;
use crate::ids::SPIDER_MAN_2099_MIGUEL_OHARA;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;

// Spider-Man 2099, Miguel O'Hara: When Spider-Man 2099 enters, return up to one target creature to its owner's hand.
// Whenever one or more creatures you control deal combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_MAN_2099_MIGUEL_OHARA,
        "Spider-Man 2099, Miguel O'Hara",
        "{4}{U}",
        &["Spider", "Human", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When Spider-Man 2099 enters, return up to one target creature to its owner's hand."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(creatures_you_control()),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more creatures you control deal combat damage to a player, draw a card."),
    )
}
