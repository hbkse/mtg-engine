use crate::helpers::*;
use crate::ids::INVASION_TACTICS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Invasion Tactics: When this enchantment enters, creatures you control get +2/+2 until end of turn.
// Whenever one or more Allies you control deal combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INVASION_TACTICS, "Invasion Tactics", "{4}{G}")
        .with_ability(
            Ability::when_enters(pump_team(2, 2))
                .with_text("When this enchantment enters, creatures you control get +2/+2 until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::player_dealt_damage(Who::Any, Some(true))
                        .source(ObjectFilter::creature().subtype("Ally").you_control()),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever one or more Allies you control deal combat damage to a player, draw a card."),
        )
}
