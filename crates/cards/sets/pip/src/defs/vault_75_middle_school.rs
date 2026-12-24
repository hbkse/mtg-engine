use crate::helpers::*;
use crate::ids::VAULT_75_MIDDLE_SCHOOL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Vault 75: Middle School: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Exile all creatures with power 4 or greater.
// II, III — Put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        VAULT_75_MIDDLE_SCHOOL,
        "Vault 75: Middle School",
        "{2}{W}{W}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::exile(Objects::Matching(ObjectFilter::creature().min_power(4))),
        )
        .with_text("I — Exile all creatures with power 4 or greater."),
    )
    .with_ability(
        Ability::chapter(
            &[2, 3],
            vec![],
            plus_one_counter(Objects::Matching(creatures_you_control())),
        )
        .with_text("II, III — Put a +1/+1 counter on each creature you control."),
    )
}
