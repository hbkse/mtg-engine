use crate::helpers::*;
use crate::ids::SPARKCASTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Sparkcaster: When this creature enters, return a red or green creature you control to its owner's hand.
// When this creature enters, it deals 1 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPARKCASTER, "Sparkcaster", "{2}{R}{G}", &["Kavu"], 5, 3)
        .with_ability(return_on_enter(
            creatures_you_control().color(Color::Red).color(Color::Green),
            "When this creature enters, return a red or green creature you control to its owner's hand.",
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player_or_planeswalker()],
                Effect::damage(1, 0),
            )
            .with_text("When this creature enters, it deals 1 damage to target player or planeswalker."),
        )
}
