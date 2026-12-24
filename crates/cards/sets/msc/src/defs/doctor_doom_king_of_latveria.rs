use crate::helpers::*;
use crate::ids::DOCTOR_DOOM_KING_OF_LATVERIA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Doctor Doom, King of Latveria: Whenever you discard one or more land cards, each opponent loses 2 life.
// At the beginning of combat on your turn, target Villain you control gains menace until end of turn. It connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOCTOR_DOOM_KING_OF_LATVERIA,
        "Doctor Doom, King of Latveria",
        "{1}{U}{B}{R}",
        &["Human", "Noble", "Villain"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        // Rule 603.2c: once for the land cards discarded together.
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::discarded(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land)),
            ),
            vec![],
            lose(2, PlayerRef::EachOpponent),
        )
        .with_text("Whenever you discard one or more land cards, each opponent loses 2 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Villain").you_control(),
            )],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Menace),
                Effect::connive_objects(Objects::Target(0)),
            ]),
        )
        .with_text("At the beginning of combat on your turn, target Villain you control gains menace until end of turn. It connives."),
    )
}
