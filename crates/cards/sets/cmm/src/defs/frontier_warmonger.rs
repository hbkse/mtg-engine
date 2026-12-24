use crate::ids::FRONTIER_WARMONGER;
use mtg_engine_core::Name;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Frontier Warmonger: Whenever one or more creatures attack one of your opponents or a planeswalker they control, those creatures gain menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FRONTIER_WARMONGER, "Frontier Warmonger", "{3}{R}", &["Human", "Warrior"], 4, 4)
        .with_ability(
            Ability::triggered(
                // Rules 508.3b / 603.2c: whoever controls the attackers.
                Trigger::OneOrMore(EventFilter::new(EventKind::Attacked).object(
                    ObjectFilter::creature().with(Predicate::AttackingPlayer {
                        player: ControllerFilter::Opponent,
                        or_planeswalker: true,
                    }),
                )),
                vec![],
                Effect::gain_keyword(Objects::Called(Name::GROUP), Keyword::Menace),
            )
            .with_text("Whenever one or more creatures attack one of your opponents or a planeswalker they control, those creatures gain menace until end of turn."),
        )
}
