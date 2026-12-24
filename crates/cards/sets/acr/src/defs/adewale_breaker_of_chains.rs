use crate::ids::ADEWALE_BREAKER_OF_CHAINS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Adéwalé, Breaker of Chains: When Adéwalé enters, reveal the top six cards of your library. Put an Assassin, Pirate, or Vehicle card from among them into your hand and the rest on the bottom of your library in a random order.
// Whenever a Vehicle you control deals combat damage to a player, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ADEWALE_BREAKER_OF_CHAINS, "Adéwalé, Breaker of Chains", "{1}{U}{B}", &["Human", "Assassin", "Pirate"], 4, 1)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(6)),
                }),
                // No "may": a card is put into the hand if there is one.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(6),
                    filter: ObjectFilter::card_in_library()
                        .subtype("Assassin")
                        .subtype("Pirate")
                        .subtype("Vehicle"),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            ]))
            .with_text("When Adéwalé enters, reveal the top six cards of your library. Put an Assassin, Pirate, or Vehicle card from among them into your hand and the rest on the bottom of your library in a random order."),
        )
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::deals_damage(
                    ObjectFilter::permanent().subtype("Vehicle").you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                None,
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::This)),
                },
            )
            .with_text("Whenever a Vehicle you control deals combat damage to a player, you may return this card from your graveyard to your hand."),
        )
}
