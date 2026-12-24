use crate::ids::KOR_LINE_SLINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kor Line-Slinger: {T}: Tap target creature with power 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOR_LINE_SLINGER,
        "Kor Line-Slinger",
        "{1}{W}",
        &["Kor", "Scout"],
        0,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().max_power(3))],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{T}: Tap target creature with power 3 or less."),
    )
}
