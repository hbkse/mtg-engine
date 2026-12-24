use crate::helpers::*;
use crate::ids::WOLFBITTEN_CAPTIVE_KRALLENHORDE_KILLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Wolfbitten Captive: {1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
// At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Krallenhorde Killer: {3}{G}: This creature gets +4/+4 until end of turn. Activate only once each turn.
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WOLFBITTEN_CAPTIVE_KRALLENHORDE_KILLER, "Wolfbitten Captive", "{G}", &["Human", "Werewolf"], 1, 1)
        .with_ability(
            Ability::activated_once_per_turn(
                vec![mana("{1}{G}")],
                vec![],
                Effect::pump_self(2, 2),
            )
            .with_text("{1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn."),
        )
        .with_ability(werewolf_transform_front())
        .with_back_face(
            CardDefinition::creature(WOLFBITTEN_CAPTIVE_KRALLENHORDE_KILLER, "Krallenhorde Killer", "", &["Werewolf"], 2, 2)
                .with_color_indicator(&[Color::Green])
                .with_ability(
                    Ability::activated_once_per_turn(
                        vec![mana("{3}{G}")],
                        vec![],
                        Effect::pump_self(4, 4),
                    )
                    .with_text("{3}{G}: This creature gets +4/+4 until end of turn. Activate only once each turn."),
                )
                .with_ability(werewolf_transform_back()),
        )
}
