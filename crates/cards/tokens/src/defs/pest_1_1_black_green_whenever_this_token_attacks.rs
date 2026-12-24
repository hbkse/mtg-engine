use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Pest", &[Color::Black, Color::Green], &["Pest"], 1, 1).with_ability(
        Ability::when_attacks(Effect::gain_life(1))
            .with_text("Whenever this token attacks, you gain 1 life."),
    )
}
