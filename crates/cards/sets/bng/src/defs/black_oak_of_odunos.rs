use crate::helpers::*;
use crate::ids::BLACK_OAK_OF_ODUNOS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Black Oak of Odunos: Defender
// {B}, Tap another untapped creature you control: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACK_OAK_OF_ODUNOS,
        "Black Oak of Odunos",
        "{2}{B}",
        &["Zombie", "Treefolk"],
        0,
        5,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::tap_matching(creatures_you_control().tapped(false).other(), 1),
            ],
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("{B}, Tap another untapped creature you control: This creature gets +1/+1 until end of turn."),
    )
}
