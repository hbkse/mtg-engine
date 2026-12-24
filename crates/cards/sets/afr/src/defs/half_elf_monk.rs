use crate::helpers::*;
use crate::ids::HALF_ELF_MONK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Half-Elf Monk: Vigilance
// Stunning Strike — {1}{W}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HALF_ELF_MONK,
        "Half-Elf Monk",
        "{3}{W}",
        &["Human", "Elf", "Monk"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Stunning Strike — {1}{W}, {T}: Tap target creature."),
    )
}
