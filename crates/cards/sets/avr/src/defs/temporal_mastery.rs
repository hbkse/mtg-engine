use crate::ids::TEMPORAL_MASTERY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Temporal Mastery: Take an extra turn after this one. Exile Temporal Mastery.
// Miracle {1}{U} (You may cast this card for its miracle cost when you draw it if it's the first card you drew this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TEMPORAL_MASTERY, "Temporal Mastery", "{5}{U}{U}")
        .with_ability(Ability::miracle("{1}{U}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![],
                },
                Effect::exile(Objects::This),
            ]),
        )
}
