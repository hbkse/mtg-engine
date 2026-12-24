use crate::helpers::*;
use crate::ids::CITIZEN_V_HELMUT_ZEMO;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Citizen V, Helmut Zemo: Lifelink
// Whenever you gain life, put a +1/+1 counter on each Villain you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CITIZEN_V_HELMUT_ZEMO,
        "Citizen V, Helmut Zemo",
        "{2}{B}",
        &["Human", "Noble", "Villain"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            plus_one_counter(Objects::Matching(
                ObjectFilter::permanent().subtype("Villain").you_control(),
            )),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on each Villain you control."),
    )
}
