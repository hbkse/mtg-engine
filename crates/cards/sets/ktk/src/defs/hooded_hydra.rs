use crate::helpers::*;
use crate::ids::HOODED_HYDRA;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Hooded Hydra: This creature enters with X +1/+1 counters on it.
// When this creature dies, create a 1/1 green Snake creature token for each +1/+1 counter on it.
// Morph {3}{G}{G}
// As this creature is turned face up, put five +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOODED_HYDRA, "Hooded Hydra", "{X}{G}{G}", &["Snake", "Hydra"], 0, 0)
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            // Rule 608.2h: the counters it had as it died.
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("ktk", token_ids::SNAKE_1_1_GREEN),
                Amount::Quantity { of: Objects::This, what: Quantity::Counters(CounterKind::PlusOnePlusOne) },
            ),
        )
        .with_text("When this creature dies, create a 1/1 green Snake creature token for each +1/+1 counter on it."),
    )
    .with_ability(Ability::morph("{3}{G}{G}"))
    .with_ability(Ability::as_turned_face_up(Effect::PutCounters {
        on: Objects::This,
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(5),
    }))
}
