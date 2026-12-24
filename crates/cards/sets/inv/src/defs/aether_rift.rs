use crate::ids::AETHER_RIFT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aether Rift: At the beginning of your upkeep, discard a card at random. If you discard a creature card this way, return it from your graveyard to the battlefield unless any player pays 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AETHER_RIFT, "Aether Rift", "{1}{R}{G}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::DiscardAtRandom {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                }.named("discarded"),
                // Rule 400.7j: the card where the discard put it.
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("discarded"),
                        filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                    },
                    // Rules 118.12 / 101.4: each player in turn order.
                    Effect::AnyPlayerMayPay {
                        cost: ResolutionCost::Life {
                            amount: Amount::Fixed(5),
                        },
                        then: None,
                        otherwise: Some(Box::new(Effect::put_onto_battlefield(Objects::named("discarded")))),
                    },
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, discard a card at random. If you discard a creature card this way, return it from your graveyard to the battlefield unless any player pays 5 life."),
    )
}
