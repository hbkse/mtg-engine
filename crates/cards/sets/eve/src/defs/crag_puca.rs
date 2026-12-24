use crate::helpers::*;
use crate::ids::CRAG_PUCA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;

// Crag Puca: {U/R}: Switch this creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRAG_PUCA,
        "Crag Puca",
        "{U/R}{U/R}{U/R}",
        &["Shapeshifter"],
        2,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U/R}")],
            vec![],
            Effect::until_end_of_turn(Objects::This, ContinuousEffectKind::SwitchPowerToughness),
        )
        .with_text("{U/R}: Switch this creature's power and toughness until end of turn."),
    )
}
