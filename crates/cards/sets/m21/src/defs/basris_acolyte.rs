use crate::helpers::*;
use crate::ids::BASRIS_ACOLYTE;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::target::TargetSpec;

// Basri's Acolyte: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// When this creature enters, put a +1/+1 counter on each of up to two other target creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BASRIS_ACOLYTE,
        "Basri's Acolyte",
        "{2}{W}{W}",
        &["Cat", "Cleric"],
        2,
        3,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control().other().up_to(Amount::Fixed(2))],
            plus_one_counter_on(Objects::EachTarget),
        )
        .with_text("When this creature enters, put a +1/+1 counter on each of up to two other target creatures you control."),
    )
}
