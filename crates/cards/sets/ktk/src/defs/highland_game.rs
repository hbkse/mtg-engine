use crate::ids::HIGHLAND_GAME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Highland Game: When this creature dies, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HIGHLAND_GAME, "Highland Game", "{1}{G}", &["Elk"], 2, 1).with_ability(
        Ability::when_dies(Effect::gain_life(2))
            .with_text("When this creature dies, you gain 2 life."),
    )
}
