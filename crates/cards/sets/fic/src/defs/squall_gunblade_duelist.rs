use crate::helpers::*;
use crate::ids::SQUALL_GUNBLADE_DUELIST;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, Predicate};

// Squall, Gunblade Duelist: First strike
// As Squall enters, choose a number.
// Whenever one or more creatures attack one of your opponents, if any of those creatures have power or toughness equal to the chosen number, Squall deals damage equal to its power to defending player.
pub fn card() -> CardDefinition {
    let chosen = || Some(Box::new(Amount::ChosenNumber));
    CardDefinition::creature(SQUALL_GUNBLADE_DUELIST, "Squall, Gunblade Duelist", "{R}{W}{B}", &["Human", "Mercenary"], 3, 2)
        .legendary()
        .with_keywords(&[Keyword::FirstStrike])
        // Rule 107.1: any number.
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Number {
            min: 0,
            max: None,
        }))
        .with_ability(
            Ability::triggered_if(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::Attacked).object(
                        ObjectFilter::creature().attacking_player(ControllerFilter::Opponent),
                    ),
                ),
                // Rules 603.4 / 608.2h: "any of those creatures", as they
                // are or last were.
                one_exists(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .among(Objects::named("them"))
                        .any_of(vec![
                            ObjectFilter::in_zone(FilterZone::Any).with(Predicate::PowerAmount {
                                min: chosen(),
                                max: chosen(),
                            }),
                            ObjectFilter::in_zone(FilterZone::Any).with(Predicate::ToughnessAmount {
                                min: chosen(),
                                max: chosen(),
                            }),
                        ]),
                ),
                vec![],
                // The defending player is the opponent attacked.
                deals_its(
                    Objects::This,
                    DamageTo::Players(PlayerRef::EachOpponent),
                    Quantity::Power,
                ),
            )
            .with_text("Whenever one or more creatures attack one of your opponents, if any of those creatures have power or toughness equal to the chosen number, Squall deals damage equal to its power to defending player."),
        )
}
