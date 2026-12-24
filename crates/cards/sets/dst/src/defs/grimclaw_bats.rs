use crate::helpers::*;
use crate::ids::GRIMCLAW_BATS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Grimclaw Bats: Flying
// {B}, Pay 1 life: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRIMCLAW_BATS, "Grimclaw Bats", "{1}{B}", &["Bat"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{B}"), Cost::PayLife(1)],
                vec![],
                Effect::pump_self(1, 1),
            )
            .with_text("{B}, Pay 1 life: This creature gets +1/+1 until end of turn."),
        )
}
