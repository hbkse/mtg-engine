use crate::helpers::*;
use crate::ids::BLINDING_SOULEATER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Blinding Souleater: {W/P}, {T}: Tap target creature. ({W/P} can be paid with either {W} or 2 life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLINDING_SOULEATER,
        "Blinding Souleater",
        "{3}",
        &["Phyrexian", "Cleric"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{W/P}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text(
            "{W/P}, {T}: Tap target creature. ({W/P} can be paid with either {W} or 2 life.)",
        ),
    )
}
