use crate::helpers::*;
use crate::ids::MOROII;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Moroii: Flying
// At the beginning of your upkeep, you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOROII, "Moroii", "{2}{U}{B}", &["Vampire"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                lose(1, PlayerRef::Controller),
            )
            .with_text("At the beginning of your upkeep, you lose 1 life."),
        )
}
