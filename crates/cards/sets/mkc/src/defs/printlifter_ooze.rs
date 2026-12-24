use crate::helpers::*;
use crate::ids::PRINTLIFTER_OOZE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Printlifter Ooze: Deathtouch
// Whenever this creature or another creature you control is turned face up, create a 0/0 green Ooze creature token with trample. The token enters with X +1/+1 counters on it, where X is the number of other creatures you control.
// Disguise {3}{G}
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRINTLIFTER_OOZE, "Printlifter Ooze", "{1}{G}", &["Ooze"], 2, 2)
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::On(EventFilter::new(EventKind::TurnedFaceUp).object(
                    ObjectFilter::permanent().any_of(vec![
                        ObjectFilter::attached_self(),
                        ObjectFilter::creature().you_control().other(),
                    ]),
                )),
                vec![],
                // Creatures other than the token: it isn't on the battlefield
                // yet as they're counted.
                Effect::create_tokens(token("mkc", token_ids::OOZE_0_0_GREEN), 1)
                    .entering_with_counters(
                        CounterKind::PlusOnePlusOne,
                        count(ObjectFilter::creature().you_control()),
                    ),
            )
            .with_text("Whenever this creature or another creature you control is turned face up, create a 0/0 green Ooze creature token with trample. The token enters with X +1/+1 counters on it, where X is the number of other creatures you control."),
        )
        .with_ability(Ability::disguise("{3}{G}"))
}
