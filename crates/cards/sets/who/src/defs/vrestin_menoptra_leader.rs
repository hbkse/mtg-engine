use crate::helpers::*;
use crate::ids::VRESTIN_MENOPTRA_LEADER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Vrestin, Menoptra Leader: Flying
// Vrestin enters with X +1/+1 counters on it.
// When Vrestin enters, create X 1/1 green and white Alien Insect creature tokens with flying.
// Whenever you attack with one or more Insects, put a +1/+1 counter on each of them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VRESTIN_MENOPTRA_LEADER, "Vrestin, Menoptra Leader", "{X}{G}{G}{W}", &["Alien", "Insect", "Scout"], 0, 0)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
            condition: None,
        }))
        .with_ability(
            Ability::when_enters(Effect::create_tokens_for(
                PlayerRef::Controller,
                token("who", token_ids::ALIEN_INSECT),
                Amount::X,
            ))
            .with_text("When Vrestin enters, create X 1/1 green and white Alien Insect creature tokens with flying."),
        )
        .with_ability(
            Ability::triggered(
                // Rules 508.3d / 603.2c: once for the declaration; "them" are
                // the attacking Insects.
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::Attacked)
                        .object(ObjectFilter::permanent().you_control().subtype("Insect")),
                ),
                vec![],
                plus_one(Objects::named("them"), 1),
            )
            .with_text("Whenever you attack with one or more Insects, put a +1/+1 counter on each of them."),
        )
}
