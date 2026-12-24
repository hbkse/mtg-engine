use crate::helpers::*;
use crate::ids::SMEAGOL_HELPFUL_GUIDE;
use mtg_engine_core::Name;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Sméagol, Helpful Guide: At the beginning of your end step, if a creature died under your control this turn, the Ring tempts you.
// Whenever the Ring tempts you, target opponent reveals cards from the top of their library until they reveal a land card. Put that card onto the battlefield tapped under your control and the rest into their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMEAGOL_HELPFUL_GUIDE,
        "Sméagol, Helpful Guide",
        "{1}{B}{G}",
        &["Halfling", "Horror"],
        4,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            // Rule 603.10a: judged as it last existed on the battlefield, so
            // "under your control".
            Condition::happened_this_turn(EventFilter::dies(creatures_you_control())),
            vec![],
            Effect::ring_tempts_you(),
        )
        .with_text("At the beginning of your end step, if a creature died under your control this turn, the Ring tempts you."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::ring_tempts_you(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::RevealUntil {
                    player: PlayerRef::Target(0),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    count: None,
                    choose: None,
                }
                .named("land"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("land"),
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
                Effect::PutIntoGraveyard(Objects::Matching(
                    ObjectFilter::in_zone(FilterZone::Library)
                        .among(Objects::Called(Name::ALL_REVEALED)),
                )),
            ]),
        )
        .with_text("Whenever the Ring tempts you, target opponent reveals cards from the top of their library until they reveal a land card. Put that card onto the battlefield tapped under your control and the rest into their graveyard."),
    )
}
