use crate::helpers::*;
use crate::ids::CORDIAL_VAMPIRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cordial Vampire: Whenever this creature or another creature dies, put a +1/+1 counter on each Vampire you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORDIAL_VAMPIRE,
        "Cordial Vampire",
        "{B}{B}",
        &["Vampire"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::creature(),
            ])),
            vec![],
            plus_one_counter(Objects::Matching(
                ObjectFilter::permanent().subtype("Vampire").you_control(),
            )),
        )
        .with_text("Whenever this creature or another creature dies, put a +1/+1 counter on each Vampire you control."),
    )
}
