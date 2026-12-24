use crate::helpers::*;
use crate::ids::WIREWOOD_LODGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Wirewood Lodge: {T}: Add {C}.
// {G}, {T}: Untap target Elf.
pub fn card() -> CardDefinition {
    CardDefinition::land(WIREWOOD_LODGE, "Wirewood Lodge")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{G}"), Cost::Tap],
                vec![TargetSpec::object(of_type("Elf"))],
                Effect::Untap(Objects::Target(0)),
            )
            .with_text("{G}, {T}: Untap target Elf."),
        )
}
