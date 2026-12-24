use crate::helpers::*;
use crate::ids::CAPTAIN_JANEWAY_ENDGAME;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Captain Janeway, Endgame: Whenever one or more Officers you control deal combat damage to a player, you draw a card and create a 1/1 red Officer creature token.
// {2}, Tap an untapped creature you control: Captain Janeway can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_JANEWAY_ENDGAME,
        "Captain Janeway, Endgame",
        "{1}{U}{R}{W}",
        &["Human", "Officer"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        // Rule 603.2c: once for each player dealt damage at the same time.
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(ObjectFilter::permanent().subtype("Officer").you_control()),
            ),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::create_tokens(token("trc", token_ids::OFFICER), 1),
            ]),
        )
        .with_text("Whenever one or more Officers you control deal combat damage to a player, you draw a card and create a 1/1 red Officer creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::tap_matching(creatures_you_control().tapped(false), 1),
            ],
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("{2}, Tap an untapped creature you control: Captain Janeway can't be blocked this turn."),
    )
}
