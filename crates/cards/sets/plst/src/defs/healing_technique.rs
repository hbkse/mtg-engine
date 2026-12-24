use crate::ids::HEALING_TECHNIQUE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Healing Technique: Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also copy it. Players may choose new targets for their copies.)
// Return target card from your graveyard to your hand. You gain life equal to that card's mana value. Exile Healing Technique.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HEALING_TECHNIQUE, "Healing Technique", "{3}{G}")
        .with_ability(Ability::demonstrate())
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own(),
            )],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    },
                },
                // A copy exiled this way ceases to exist (rule 704.5e).
                Effect::exile(Objects::This),
            ]),
        )
}
