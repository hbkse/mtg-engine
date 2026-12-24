use crate::helpers::*;
use crate::ids::BEACON_BEHEMOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Beacon Behemoth: {1}: Target creature with power 5 or greater gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEACON_BEHEMOTH,
        "Beacon Behemoth",
        "{3}{G}{G}",
        &["Beast"],
        5,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::object(ObjectFilter::creature().min_power(5))],
            Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
        )
        .with_text(
            "{1}: Target creature with power 5 or greater gains vigilance until end of turn.",
        ),
    )
}
