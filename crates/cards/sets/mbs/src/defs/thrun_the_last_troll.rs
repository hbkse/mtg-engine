use crate::helpers::*;
use crate::ids::THRUN_THE_LAST_TROLL;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Thrun, the Last Troll: This spell can't be countered.
// Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// {1}{G}: Regenerate Thrun.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRUN_THE_LAST_TROLL,
        "Thrun, the Last Troll",
        "{2}{G}{G}",
        &["Troll", "Shaman"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Keyword::Hexproof])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{G}: Regenerate Thrun."),
    )
}
