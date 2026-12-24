use crate::helpers::*;
use crate::ids::PROPHET_OF_THE_SCARAB;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Prophet of the Scarab: Vigilance
// When this creature enters, draw cards equal to the number of Zombies you control or the number of Zombie cards in your graveyard, whichever is greater.
pub fn card() -> CardDefinition {
    let on_battlefield = || count(ObjectFilter::permanent().subtype("Zombie").you_control());
    let in_graveyard = || {
        count(
            ObjectFilter::card_in_graveyard()
                .subtype("Zombie")
                .you_own(),
        )
    };
    CardDefinition::creature(
        PROPHET_OF_THE_SCARAB,
        "Prophet of the Scarab",
        "{4}{U}",
        &["Zombie", "Wizard"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::IfElse {
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Minus(Box::new(on_battlefield()), Box::new(in_graveyard())),
                    n: 0,
                }),
                then: Box::new(on_battlefield()),
                otherwise: Box::new(in_graveyard()),
            },
        })
        .with_text("When this creature enters, draw cards equal to the number of Zombies you control or the number of Zombie cards in your graveyard, whichever is greater."),
    )
}
