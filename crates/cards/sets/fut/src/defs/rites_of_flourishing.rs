use crate::ids::RITES_OF_FLOURISHING;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Rites of Flourishing: At the beginning of each player's draw step, that player draws an additional card.
// Each player may play an additional land on each of their turns.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RITES_OF_FLOURISHING, "Rites of Flourishing", "{2}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Draw, Who::Any),
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Triggering,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of each player's draw step, that player draws an additional card."),
        )
        // Rule 305.2.
        .with_ability(Ability::Static(StaticAbility::PlayersPlayAdditionalLand {
            who: Who::Any,
        }))
}
