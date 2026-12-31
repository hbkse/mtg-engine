use crate::helpers::*;
use crate::ids::KRUIN_OUTLAW_TERROR_OF_KRUIN_PASS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Kruin Outlaw: First strike
// At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Terror of Kruin Pass: Double strike
// Werewolves you control have menace. (A creature with menace can't be blocked except by two or more creatures.)
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRUIN_OUTLAW_TERROR_OF_KRUIN_PASS,
        "Kruin Outlaw",
        "{1}{R}{R}",
        &["Human", "Rogue", "Werewolf"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            KRUIN_OUTLAW_TERROR_OF_KRUIN_PASS,
            "Terror of Kruin Pass",
            "",
            &["Werewolf"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Red])
        .with_keywords(&[Keyword::DoubleStrike])
        .with_ability(Ability::grant(
            ObjectFilter::permanent().you_control().subtype("Werewolf"),
            Keyword::Menace,
        ))
        .with_ability(werewolf_transform_back()),
    )
}
