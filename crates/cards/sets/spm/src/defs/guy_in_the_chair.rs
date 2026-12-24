use crate::helpers::*;
use crate::ids::GUY_IN_THE_CHAIR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Guy in the Chair: {T}: Add one mana of any color.
// Web Support — {2}{G}, {T}: Put a +1/+1 counter on target Spider. Activate only as a sorcery.
// (Web Support is an ability word, rule 207.2c.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUY_IN_THE_CHAIR,
        "Guy in the Chair",
        "{2}{G}",
        &["Human", "Advisor"],
        2,
        3,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{2}{G}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent().subtype("Spider"))],
            plus_counter(0),
        )
        .with_text("Web Support — {2}{G}, {T}: Put a +1/+1 counter on target Spider. Activate only as a sorcery."),
    )
}
