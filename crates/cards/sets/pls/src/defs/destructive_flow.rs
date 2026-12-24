use crate::ids::DESTRUCTIVE_FLOW;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Destructive Flow: At the beginning of each player's upkeep, that player sacrifices a nonbasic land of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DESTRUCTIVE_FLOW, "Destructive Flow", "{B}{R}{G}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Triggering,
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic),
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of each player's upkeep, that player sacrifices a nonbasic land of their choice."),
    )
}
