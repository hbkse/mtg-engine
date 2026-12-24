use crate::ids::MYSTIC_SKYFISH;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Mystic Skyfish: Whenever you draw your second card each turn, this creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYSTIC_SKYFISH, "Mystic Skyfish", "{2}{U}", &["Fish"], 3, 1)
        .with_ability(
            Ability::triggered(
                Trigger::draws(Who::You, Some(2)),
                vec![],
                Effect::gain_keyword(Objects::This, Flying),
            )
            .with_text("Whenever you draw your second card each turn, this creature gains flying until end of turn."),
        )
}
