use crate::ids::BLOODLUST_INCITER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bloodlust Inciter: {T}: Target creature gains haste until end of turn. (It can attack and {T} this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODLUST_INCITER,
        "Bloodlust Inciter",
        "{R}",
        &["Human", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        )
        .with_text("{T}: Target creature gains haste until end of turn."),
    )
}
