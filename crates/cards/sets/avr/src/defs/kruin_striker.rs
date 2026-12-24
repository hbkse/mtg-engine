use crate::helpers::*;
use crate::ids::KRUIN_STRIKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Kruin Striker: Whenever another creature you control enters, this creature gets +1/+0 and gains trample until end of turn. (It can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(KRUIN_STRIKER, "Kruin Striker", "{1}{R}", &["Human", "Warrior"], 2, 1).with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other()),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 0),
                Effect::gain_keyword(Objects::This, Keyword::Trample),
            ]),
        )
        .with_text("Whenever another creature you control enters, this creature gets +1/+0 and gains trample until end of turn."),
    )
}
