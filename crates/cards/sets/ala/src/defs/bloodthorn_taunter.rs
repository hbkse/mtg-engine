use crate::ids::BLOODTHORN_TAUNTER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bloodthorn Taunter: Haste
// {T}: Target creature with power 5 or greater gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODTHORN_TAUNTER,
        "Bloodthorn Taunter",
        "{1}{R}",
        &["Human", "Scout"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().min_power(5))],
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        )
        .with_text("{T}: Target creature with power 5 or greater gains haste until end of turn."),
    )
}
