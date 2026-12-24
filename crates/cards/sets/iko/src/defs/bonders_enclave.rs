use crate::helpers::*;
use crate::ids::BONDERS_ENCLAVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Bonders' Enclave: {T}: Add {C}.
// {3}, {T}: Draw a card. Activate only if you control a creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::land(BONDERS_ENCLAVE, "Bonders' Enclave")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::draw(1),
                false,
                false,
                Some(you_control_one(ObjectFilter::creature().min_power(4))),
            )
            .with_text("{3}, {T}: Draw a card. Activate only if you control a creature with power 4 or greater."),
        )
}
