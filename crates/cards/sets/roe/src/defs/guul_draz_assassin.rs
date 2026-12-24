use crate::helpers::*;
use crate::ids::GUUL_DRAZ_ASSASSIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Guul Draz Assassin: Level up {1}{B} ({1}{B}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 2-3
// 2/2
// {B}, {T}: Target creature gets -2/-2 until end of turn.
// LEVEL 4+
// 4/4
// {B}, {T}: Target creature gets -4/-4 until end of turn.
pub fn card() -> CardDefinition {
    let shrink = |n: i32, text: &str| {
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, -n, -n),
        )
        .with_text(text)
    };
    CardDefinition::creature(
        GUUL_DRAZ_ASSASSIN,
        "Guul Draz Assassin",
        "{B}",
        &["Vampire", "Assassin"],
        1,
        1,
    )
    .with_ability(Ability::level_up("{1}{B}"))
    .level_band(
        2,
        Some(3),
        2,
        2,
        vec![shrink(
            2,
            "{B}, {T}: Target creature gets -2/-2 until end of turn.",
        )],
    )
    .level_band(
        4,
        None,
        4,
        4,
        vec![shrink(
            4,
            "{B}, {T}: Target creature gets -4/-4 until end of turn.",
        )],
    )
}
