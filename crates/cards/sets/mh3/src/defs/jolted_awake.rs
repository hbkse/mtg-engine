use crate::ids::JOLTED_AWAKE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jolted Awake: Choose up to one target artifact or creature card in your graveyard. You get {E}{E} (two energy counters). Then you may pay an amount of {E} equal to that card's mana value. If you do, return it from your graveyard to the battlefield.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    let card = || {
        ObjectFilter::card_in_graveyard()
            .any_type(&[CardType::Artifact, CardType::Creature])
            .you_own()
    };
    CardDefinition::sorcery(JOLTED_AWAKE, "Jolted Awake", "{W}")
        .spell(
            vec![TargetSpec::object(card()).optional()],
            Effect::seq(vec![
                Effect::energy(PlayerRef::Controller, 2),
                // With no card chosen there's nothing to pay for.
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: card(),
                    },
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Energy {
                            amount: Amount::Quantity {
                                of: Objects::Target(0),
                                what: Quantity::ManaValue,
                            },
                        },
                        then: Some(Box::new(Effect::put_onto_battlefield(Objects::Target(0)))),
                        otherwise: None,
                    },
                ),
            ]),
        )
        .with_ability(Ability::cycling("{2}"))
}
