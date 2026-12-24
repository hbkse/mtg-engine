use crate::helpers::*;
use crate::ids::SHAPER_GUILDMAGE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Shaper Guildmage: {W}, {T}: Target creature gains first strike until end of turn.
// {B}, {T}: Target creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAPER_GUILDMAGE,
        "Shaper Guildmage",
        "{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        )
        .with_text("{W}, {T}: Target creature gains first strike until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 0),
        )
        .with_text("{B}, {T}: Target creature gets +1/+0 until end of turn."),
    )
}
