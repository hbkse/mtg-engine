use crate::helpers::*;
use crate::ids::LYRA_ARCHANGEL_OF_DAWN;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Lyra, Archangel of Dawn: Flying
// Whenever you gain life, put a +1/+1 counter on each Angel you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LYRA_ARCHANGEL_OF_DAWN,
        "Lyra, Archangel of Dawn",
        "{2}{W}",
        &["Angel", "Knight"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            plus_one_counter(Objects::Matching(
                ObjectFilter::permanent().subtype("Angel").you_control(),
            )),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on each Angel you control."),
    )
}
