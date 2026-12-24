use crate::ids::IGNITE_MEMORIES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Ignite Memories: Target player reveals a card at random from their hand. Ignite Memories deals damage to that player equal to that card's mana value.
// Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)
pub fn card() -> CardDefinition {
    let their_hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::sorcery(IGNITE_MEMORIES, "Ignite Memories", "{4}{R}")
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::ChooseAtRandom {
                    among: Objects::Matching(their_hand()),
                    filter: their_hand(),
                    count: 1,
                }
                .named("chosen"),
                Effect::Reveal(Objects::named("chosen")).named("revealed"),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::named("revealed"),
                        what: Quantity::ManaValue,
                    },
                },
            ]),
        )
        .with_ability(Ability::storm())
}
