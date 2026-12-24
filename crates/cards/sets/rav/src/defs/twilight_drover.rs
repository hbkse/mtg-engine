use crate::helpers::*;
use crate::ids::TWILIGHT_DROVER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Twilight Drover: Whenever a creature token leaves the battlefield, put a +1/+1 counter on this creature.
// {2}{W}, Remove a +1/+1 counter from this creature: Create two 1/1 white Spirit creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWILIGHT_DROVER,
        "Twilight Drover",
        "{2}{W}",
        &["Spirit"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::leaves_battlefield(ObjectFilter::creature().token(true)),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever a creature token leaves the battlefield, put a +1/+1 counter on this creature.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{W}"),
                Cost::RemoveCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    count: 1,
                },
            ],
            vec![],
            Effect::create_tokens(token("rav", token_ids::SPIRIT_1_1_WHITE_FLYING), 2),
        )
        .with_text("{2}{W}, Remove a +1/+1 counter from this creature: Create two 1/1 white Spirit creature tokens with flying."),
    )
}
