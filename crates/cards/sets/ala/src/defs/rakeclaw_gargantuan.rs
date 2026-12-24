use crate::helpers::*;
use crate::ids::RAKECLAW_GARGANTUAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rakeclaw Gargantuan: {1}: Target creature with power 5 or greater gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKECLAW_GARGANTUAN,
        "Rakeclaw Gargantuan",
        "{2}{R}{G}{W}",
        &["Beast"],
        5,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::object(ObjectFilter::creature().min_power(5))],
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        )
        .with_text(
            "{1}: Target creature with power 5 or greater gains first strike until end of turn.",
        ),
    )
}
