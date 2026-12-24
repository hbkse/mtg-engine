use crate::helpers::*;
use crate::ids::MANA_VORTEX;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Mana Vortex: When you cast this spell, counter it unless you sacrifice a land.
// At the beginning of each player's upkeep, that player sacrifices a land of their choice.
// When there are no lands on the battlefield, sacrifice this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MANA_VORTEX, "Mana Vortex", "{1}{U}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::counter(Objects::This))),
                },
            )
            .with_text("When you cast this spell, counter it unless you sacrifice a land."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::Triggering,
                    filter: ObjectFilter::permanent().with_type(CardType::Land),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of each player's upkeep, that player sacrifices a land of their choice."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::State(Condition::Not(Box::new(one_exists(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )))),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("When there are no lands on the battlefield, sacrifice this enchantment."),
        )
}
