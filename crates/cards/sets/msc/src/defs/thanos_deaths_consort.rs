use crate::helpers::*;
use crate::ids::THANOS_DEATHS_CONSORT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Thanos, Death's Consort: Lifelink
// Whenever another creature dies, put a +1/+1 counter on Thanos.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THANOS_DEATHS_CONSORT,
        "Thanos, Death's Consort",
        "{2}{B}{B}",
        &["Eternal", "Villain"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever another creature dies, put a +1/+1 counter on Thanos."),
    )
}
