use crate::helpers::*;
use crate::ids::FIRES_OF_VICTORY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fires of Victory: Kicker {2}{U} (You may pay an additional {2}{U} as you cast this spell.)
// If this spell was kicked, draw a card. Fires of Victory deals damage to target creature or planeswalker equal to the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIRES_OF_VICTORY, "Fires of Victory", "{1}{R}")
        .with_ability(Ability::kicker("{2}{U}"))
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::seq(vec![
                Effect::when(Condition::Kicked, Effect::draw(1)),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: count(ObjectFilter::card_in_hand().you_control()),
                },
            ]),
        )
}
