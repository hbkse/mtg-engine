use crate::helpers::*;
use crate::ids::VROCK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Vrock: Flying
// Toxic Spores — At the beginning of your end step, if a permanent you controlled left the battlefield this turn, each opponent loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VROCK, "Vrock", "{3}{B}{B}", &["Bird", "Demon"], 3, 3)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            disappear(),
            vec![],
            lose(3, PlayerRef::EachOpponent),
        )
        .with_text("Toxic Spores — At the beginning of your end step, if a permanent you controlled left the battlefield this turn, each opponent loses 3 life."),
    )
}
