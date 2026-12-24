use crate::helpers::{count, creatures_you_control};
use crate::ids::VOICE_OF_MANY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Voice of Many: When this creature enters, draw a card for each opponent who controls fewer creatures than you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VOICE_OF_MANY, "Voice of Many", "{2}{G}{G}", &["Elf", "Druid"], 3, 3)
        .with_ability(
            Ability::when_enters(Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::CountPlayers {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            Box::new(count(creatures_you_control())),
                            Box::new(count(ObjectFilter::creature().controlled_by_that_player())),
                        ),
                        n: 1,
                    }),
                },
            })
            .with_text("When this creature enters, draw a card for each opponent who controls fewer creatures than you."),
        )
}
