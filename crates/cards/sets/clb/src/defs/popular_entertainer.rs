use crate::helpers::*;
use crate::ids::POPULAR_ENTERTAINER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Popular Entertainer: Commander creatures you own have "Whenever one or more creatures you control deal combat damage to a player, goad target creature that player controls." (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    background(POPULAR_ENTERTAINER, "Popular Entertainer", "{1}{R}").with_ability(commander_creatures_have(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(creatures_you_control()),
            ),
            vec![TargetSpec::object(
                ObjectFilter::creature().triggering_player_controls(),
            )],
            Effect::goad(Objects::Target(0)),
        )
        .with_text("Whenever one or more creatures you control deal combat damage to a player, goad target creature that player controls."),
    ))
}
