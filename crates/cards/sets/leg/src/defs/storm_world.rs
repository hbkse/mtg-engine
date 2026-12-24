use crate::helpers::*;
use crate::ids::STORM_WORLD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Storm World: At the beginning of each player's upkeep, this enchantment deals X damage to that player, where X is 4 minus the number of cards in their hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STORM_WORLD, "Storm World", "{R}")
        .with_supertype(mtg_engine_core::card::Supertype::World)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::at_least_zero(Amount::Minus(
                        Box::new(Amount::Fixed(4)),
                        Box::new(count(
                            ObjectFilter::card_in_hand().triggering_player_controls(),
                        )),
                    )),
                },
            )
            .with_text("At the beginning of each player's upkeep, this enchantment deals X damage to that player, where X is 4 minus the number of cards in their hand."),
        )
}
