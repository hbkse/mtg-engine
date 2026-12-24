use crate::ids::AGRUS_KOS_WOJEK_VETERAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Agrus Kos, Wojek Veteran: Whenever Agrus Kos attacks, attacking red creatures get +2/+0 and attacking white creatures get +0/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGRUS_KOS_WOJEK_VETERAN,
        "Agrus Kos, Wojek Veteran",
        "{3}{R}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature().attacking().color(Color::Red)),
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(0),
                },
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature().attacking().color(Color::White)),
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(2),
                },
            ]),
        )
        .with_text("Whenever Agrus Kos attacks, attacking red creatures get +2/+0 and attacking white creatures get +0/+2 until end of turn."),
    )
}
