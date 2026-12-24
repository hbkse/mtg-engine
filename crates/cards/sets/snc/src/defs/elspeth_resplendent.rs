use crate::helpers::*;
use crate::ids::ELSPETH_RESPLENDENT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Elspeth Resplendent: +1: Choose up to one target creature. Put a +1/+1 counter and a counter from among flying, first strike, lifelink, or vigilance on it.
// −3: Look at the top seven cards of your library. You may put a permanent card with mana value 3 or less from among them onto the battlefield with a shield counter on it. Put the rest on the bottom of your library in a random order.
// −7: Create five 3/3 white Angel creature tokens with flying.
pub fn card() -> CardDefinition {
    let keyword_counter = |name: &str| put_counters(Objects::Target(0), named(name), 1);
    CardDefinition::planeswalker(
        ELSPETH_RESPLENDENT,
        "Elspeth Resplendent",
        "{3}{W}{W}",
        "Elspeth",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().optional()],
            // Rule 122.1b: a keyword counter gives the keyword.
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature(),
                },
                Effect::seq(vec![
                    plus_one_counter(Objects::Target(0)),
                    Effect::ChoiceOf(vec![
                        keyword_counter("flying"),
                        keyword_counter("first strike"),
                        keyword_counter("lifelink"),
                        keyword_counter("vigilance"),
                    ]),
                ]),
            ),
        )
        .with_text("+1: Choose up to one target creature. Put a +1/+1 counter and a counter from among flying, first strike, lifelink, or vigilance on it."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(7),
                    filter: permanent_card(FilterZone::Library).max_mana_value(3),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Stay,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                }.named("taken"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("taken"),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![(CounterKind::shield(), Amount::Fixed(1))],
                },
            ]),
        )
        .with_text("−3: Look at the top seven cards of your library. You may put a permanent card with mana value 3 or less from among them onto the battlefield with a shield counter on it. Put the rest on the bottom of your library in a random order."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::create_tokens(token("snc", token_ids::ANGEL_3_3_WHITE_FLYING), 5),
        )
        .with_text("−7: Create five 3/3 white Angel creature tokens with flying."),
    )
}
