use crate::helpers::*;
use crate::ids::RIPTIDE_LABORATORY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Riptide Laboratory: {T}: Add {C}.
// {1}{U}, {T}: Return target Wizard you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::land(RIPTIDE_LABORATORY, "Riptide Laboratory")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}"), Cost::Tap],
                vec![TargetSpec::object(of_type("Wizard").you_control())],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{1}{U}, {T}: Return target Wizard you control to its owner's hand."),
        )
}
