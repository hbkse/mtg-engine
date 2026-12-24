use crate::helpers::*;
use crate::ids::SNAPPING_CREEPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Snapping Creeper: Landfall — Whenever a land you control enters, this creature gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SNAPPING_CREEPER, "Snapping Creeper", "{2}{G}", &["Plant"], 2, 3).with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Vigilance),
        )
        .with_text("Landfall — Whenever a land you control enters, this creature gains vigilance until end of turn."),
    )
}
