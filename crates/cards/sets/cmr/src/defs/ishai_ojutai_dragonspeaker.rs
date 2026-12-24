use crate::ids::ISHAI_OJUTAI_DRAGONSPEAKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Ishai, Ojutai Dragonspeaker: Flying
// Whenever an opponent casts a spell, put a +1/+1 counter on Ishai.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ISHAI_OJUTAI_DRAGONSPEAKER,
        "Ishai, Ojutai Dragonspeaker",
        "{2}{W}{U}",
        &["Bird", "Monk"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever an opponent casts a spell, put a +1/+1 counter on Ishai."),
    )
}
