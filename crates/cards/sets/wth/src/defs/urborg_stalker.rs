use crate::helpers::*;
use crate::ids::URBORG_STALKER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Urborg Stalker: At the beginning of each player's upkeep, if that player controls a nonblack, nonland permanent, this creature deals 1 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URBORG_STALKER,
        "Urborg Stalker",
        "{3}{B}",
        &["Horror"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            one_exists(
                ObjectFilter::permanent()
                    .not_color(Color::Black)
                    .not_type(CardType::Land)
                    .controlled_by(ControllerFilter::ActivePlayer),
            ),
            vec![],
            Effect::damage(1, DamageTo::Players(PlayerRef::Triggering)),
        )
        .with_text("At the beginning of each player's upkeep, if that player controls a nonblack, nonland permanent, this creature deals 1 damage to that player."),
    )
}
