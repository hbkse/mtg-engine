use crate::helpers::*;
use crate::ids::MINION_MISSILE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Minion Missile: As an additional cost to cast this spell, sacrifice a creature or discard a card.
// Destroy target creature. Minion Missile deals 2 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MINION_MISSILE, "Minion Missile", "{1}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeOrDiscard {
            sacrifice: creatures_you_control(),
            discard: ObjectFilter::card_in_hand(),
        }))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    amount: Amount::Fixed(2),
                },
            ]),
        )
}
