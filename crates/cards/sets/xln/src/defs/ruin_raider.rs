use crate::ids::RUIN_RAIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ruin Raider: Raid — At the beginning of your end step, if you attacked this turn, reveal the top card of your library and put that card into your hand. You lose life equal to the card's mana value.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        RUIN_RAIDER,
        "Ruin Raider",
        "{2}{B}",
        &["Orc", "Pirate"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::you_attacked_this_turn(),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::ReturnToHand(top()).named("returned"),
                // The card in hand is the new object it became (rule 400.7).
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::named("returned"),
                        what: Quantity::ManaValue,
                    },
                },
            ]),
        )
        .with_text("Raid — At the beginning of your end step, if you attacked this turn, reveal the top card of your library and put that card into your hand. You lose life equal to the card's mana value."),
    )
}
