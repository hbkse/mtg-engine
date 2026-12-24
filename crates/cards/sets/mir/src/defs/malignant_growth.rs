use crate::helpers::*;
use crate::ids::MALIGNANT_GROWTH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::turn::Step;

// Malignant Growth: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// At the beginning of your upkeep, put a growth counter on this enchantment.
// At the beginning of each opponent's draw step, that player draws an additional card for each growth counter on this enchantment, then this enchantment deals damage to the player equal to the number of cards they drew this way.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MALIGNANT_GROWTH, "Malignant Growth", "{3}{G}{U}")
        .with_ability(Ability::cumulative_upkeep("{1}"))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                put_counters(Objects::This, named("growth"), 1),
            )
            .with_text("At the beginning of your upkeep, put a growth counter on this enchantment."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Draw, Who::Opponent),
                vec![],
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::ActivePlayer,
                        count: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("growth")),
                        },
                    }
                    .named("drawn"),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::ActivePlayer),
                        amount: Amount::named("drawn"),
                    },
                ]),
            )
            .with_text("At the beginning of each opponent's draw step, that player draws an additional card for each growth counter on this enchantment, then this enchantment deals damage to the player equal to the number of cards they drew this way."),
        )
}
