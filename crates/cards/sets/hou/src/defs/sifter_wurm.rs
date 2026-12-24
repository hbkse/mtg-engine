use crate::ids::SIFTER_WURM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sifter Wurm: Trample
// When this creature enters, scry 3, then reveal the top card of your library. You gain life equal to that card's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SIFTER_WURM, "Sifter Wurm", "{5}{G}{G}", &["Wurm"], 7, 7).with_keywords(&[Keyword::Trample]).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::scry(3),
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::TopOfLibrary {
                            of: PlayerRef::Controller,
                            count: Box::new(Amount::Fixed(1)),
                        },
                        what: Quantity::ManaValue,
                    },
                },
            ]),
        )
        .with_text("When this creature enters, scry 3, then reveal the top card of your library. You gain life equal to that card's mana value."),
    )
}
