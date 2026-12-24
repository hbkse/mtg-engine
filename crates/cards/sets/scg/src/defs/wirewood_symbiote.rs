use crate::helpers::*;
use crate::ids::WIREWOOD_SYMBIOTE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wirewood Symbiote: Return an Elf you control to its owner's hand: Untap target creature. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WIREWOOD_SYMBIOTE,
        "Wirewood Symbiote",
        "{G}",
        &["Insect"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::return_permanent(of_type("Elf"))],
            vec![TargetSpec::creature()],
            Effect::Untap(Objects::Target(0)),
        )
        .activate_only_once_each_turn()
        .with_text("Return an Elf you control to its owner's hand: Untap target creature. Activate only once each turn."),
    )
}
