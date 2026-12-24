use crate::helpers::*;
use crate::ids::U_S_S_ENTERPRISE_D_GALAXY_CLASS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::mechanics::station::charge;
use mtg_engine_core::target::ObjectFilter;

// U.S.S. Enterprise-D, Galaxy-Class: Whenever one or more charge counters are put on U.S.S. Enterprise-D for the first time each turn, exile the top card of your library. You may play that card this turn.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 7+.)
// 7+ | Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        U_S_S_ENTERPRISE_D_GALAXY_CLASS,
        "U.S.S. Enterprise-D, Galaxy-Class",
        "{3}",
    )
    .legendary()
    .with_subtypes(&["Spacecraft"])
    .with_pt(4, 5)
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::CountersPut)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::Counter(charge()))
                    .with(EventPredicate::NthAboutObject(1)),
            ),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("Whenever one or more charge counters are put on U.S.S. Enterprise-D for the first time each turn, exile the top card of your library. You may play that card this turn."),
    )
    .with_ability(Ability::station())
    .station_symbol(
        7,
        vec![
            Ability::Keyword(Keyword::Flying),
            Ability::Keyword(Keyword::Vigilance),
        ],
        true,
    )
}
