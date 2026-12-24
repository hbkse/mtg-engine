use crate::helpers::*;
use crate::ids::SOUL_BARRIER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Soul Barrier: Whenever an opponent casts a creature spell, this enchantment deals 2 damage to that player unless they pay {2}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SOUL_BARRIER, "Soul Barrier", "{2}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::Opponent,
                ObjectFilter::spell().with_type(CardType::Creature),
            ),
            vec![],
            // Rule 118.12: "unless they pay".
            Effect::PayOrElse {
                payer: PlayerRef::Triggering,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(2),
                })),
            },
        )
        .with_text("Whenever an opponent casts a creature spell, this enchantment deals 2 damage to that player unless they pay {2}."),
    )
}
