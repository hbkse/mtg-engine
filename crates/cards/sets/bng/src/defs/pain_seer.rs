use crate::ids::PAIN_SEER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pain Seer: Inspired — Whenever this creature becomes untapped, reveal the top card of your library and put that card into your hand. You lose life equal to that card's mana value.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(PAIN_SEER, "Pain Seer", "{1}{B}", &["Human", "Wizard"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::becomes_untapped(ObjectFilter::attached_self()),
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
            .with_text("Inspired — Whenever this creature becomes untapped, reveal the top card of your library and put that card into your hand. You lose life equal to that card's mana value."),
        )
}
