use crate::helpers::*;
use crate::ids::SAVRA_QUEEN_OF_THE_GOLGARI;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Savra, Queen of the Golgari: Whenever you sacrifice a black creature, you may pay 2 life. If you do, each other player sacrifices a creature of their choice.
// Whenever you sacrifice a green creature, you may gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAVRA_QUEEN_OF_THE_GOLGARI,
        "Savra, Queen of the Golgari",
        "{2}{B}{G}",
        &["Elf", "Shaman"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(creatures_you_control().color(Color::Black)),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Life {
                    amount: Amount::Fixed(2),
                },
                then: Some(Box::new(Effect::PlayerSacrifices {
                    // Rule 101.4: each player chooses in turn order, then all of them
                    // are sacrificed at once.
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever you sacrifice a black creature, you may pay 2 life. If you do, each other player sacrifices a creature of their choice."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(creatures_you_control().color(Color::Green)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(2)),
            },
        )
        .with_text("Whenever you sacrifice a green creature, you may gain 2 life."),
    )
}
