use crate::helpers::*;
use crate::ids::FRENZIED_GORESPAWN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Frenzied Gorespawn: When this creature enters, for each opponent, goad target creature that player controls. (Until your next turn, those creatures attack each combat if able and attack a player other than you if able.)
// Whenever one or more creatures attack one of your opponents, those creatures gain menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRENZIED_GORESPAWN,
        "Frenzied Gorespawn",
        "{3}{B}{R}",
        &["Horror"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            // Two players: the one opponent.
            vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
            Effect::goad(Objects::Target(0)),
        )
        .with_text("When this creature enters, for each opponent, goad target creature that player controls. (Until your next turn, those creatures attack each combat if able and attack a player other than you if able.)"),
    )
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: "those creatures" are the ones that attacked
            // the player, whoever controls them.
            Trigger::OneOrMore(EventFilter::new(EventKind::Attacked).object(
                ObjectFilter::creature().attacking_player(ControllerFilter::Opponent),
            )),
            vec![],
            Effect::gain_keyword(Objects::named("them"), Keyword::Menace),
        )
        .with_text("Whenever one or more creatures attack one of your opponents, those creatures gain menace until end of turn."),
    )
}
