use crate::helpers::*;
use crate::ids::NEST_OF_SCARABS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Nest of Scarabs: Whenever you put one or more -1/-1 counters on a creature, create that many 1/1 black Insect creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NEST_OF_SCARABS, "Nest of Scarabs", "{2}{B}").with_ability(
        Ability::triggered(
            Trigger::counters_put(
                ObjectFilter::creature(),
                CounterKind::MinusOneMinusOne,
                Who::You,
            ),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("akh", token_ids::INSECT_1_1_BLACK),
                Amount::EventAmount,
            ),
        )
        .with_text("Whenever you put one or more -1/-1 counters on a creature, create that many 1/1 black Insect creature tokens."),
    )
}
