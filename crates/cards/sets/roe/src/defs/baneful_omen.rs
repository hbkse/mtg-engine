use crate::ids::BANEFUL_OMEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Baneful Omen: At the beginning of your end step, you may reveal the top card of your library. If you do, each opponent loses life equal to that card's mana value.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::enchantment(BANEFUL_OMEN, "Baneful Omen", "{4}{B}{B}{B}").with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            // A card to reveal.
            Effect::when(
                Condition::Matches {
                    what: top(),
                    filter: ObjectFilter::card_in_library(),
                },
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::Reveal(top()),
                        Effect::LoseLife {
                            player: PlayerRef::EachOpponent,
                            amount: Amount::Quantity {
                                of: top(),
                                what: Quantity::ManaValue,
                            },
                        },
                    ])),
                },
            ),
        )
        .with_text("At the beginning of your end step, you may reveal the top card of your library. If you do, each opponent loses life equal to that card's mana value."),
    )
}
