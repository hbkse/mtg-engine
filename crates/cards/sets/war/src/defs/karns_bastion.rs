use crate::helpers::*;
use crate::ids::KARNS_BASTION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Karn's Bastion: {T}: Add {C}.
// {4}, {T}: Proliferate.
pub fn card() -> CardDefinition {
    CardDefinition::land(KARNS_BASTION, "Karn's Bastion")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                Effect::Proliferate,
            )
            .with_text("{4}, {T}: Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)"),
        )
}
