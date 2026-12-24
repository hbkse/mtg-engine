use crate::helpers::*;
use crate::ids::CHARGE_OF_THE_MITES;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Charge of the Mites: Choose one —
// • Charge of the Mites deals damage equal to the number of creatures you control to target creature or planeswalker.
// • Create two 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and "This token can't block." (Players dealt combat damage by them also get a poison counter.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHARGE_OF_THE_MITES, "Charge of the Mites", "{2}{W}").modal(vec![
        (
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(creatures_you_control()),
            },
        ),
        (
            vec![],
            Effect::create_tokens(token("one", token_ids::PHYREXIAN_MITE), 2),
        ),
    ])
}
