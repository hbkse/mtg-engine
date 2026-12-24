use crate::ids::KEEPER_OF_FABLES;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Keeper of Fables: Whenever one or more non-Human creatures you control deal combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KEEPER_OF_FABLES, "Keeper of Fables", "{3}{G}{G}", &["Cat"], 4, 5)
        .with_ability(
            // Rule 603.2c: once for the creatures' damage dealt together.
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::player_dealt_damage(Who::Any, Some(true)).source(
                        ObjectFilter::creature()
                            .you_control()
                            .not_subtype("Human"),
                    ),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever one or more non-Human creatures you control deal combat damage to a player, draw a card."),
        )
}
