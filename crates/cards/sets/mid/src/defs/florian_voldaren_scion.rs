use crate::ids::FLORIAN_VOLDAREN_SCION;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
    RestDestination,
};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Florian, Voldaren Scion: First strike
// At the beginning of each of your postcombat main phases, look at the top X cards of your library, where X is the total amount of life your opponents lost this turn. Exile one of those cards and put the rest on the bottom of your library in a random order. You may play the exiled card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLORIAN_VOLDAREN_SCION,
        "Florian, Voldaren Scion",
        "{1}{B}{R}",
        &["Vampire", "Noble"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PostcombatMain, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::SumEvents {
                        event: EventFilter::life_lost(Who::Opponent),
                        window: Window::ThisTurn,
                    }),
                    filter: ObjectFilter::in_zone(FilterZone::Library),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                }.named("taken"),
                Effect::MayPlay {
                    what: Objects::named("taken"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms::default(),
                },
            ]),
        )
        .with_text("At the beginning of each of your postcombat main phases, look at the top X cards of your library, where X is the total amount of life your opponents lost this turn. Exile one of those cards and put the rest on the bottom of your library in a random order. You may play the exiled card this turn."),
    )
}
