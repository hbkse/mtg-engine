use crate::helpers::*;
use crate::ids::ALPHA_KAVU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Alpha Kavu: {1}{G}: Target Kavu creature gets -1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALPHA_KAVU, "Alpha Kavu", "{2}{G}", &["Kavu"], 2, 2).with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![TargetSpec::object(ObjectFilter::creature().subtype("Kavu"))],
            Effect::pump(0, -1, 1),
        )
        .with_text("{1}{G}: Target Kavu creature gets -1/+1 until end of turn."),
    )
}
