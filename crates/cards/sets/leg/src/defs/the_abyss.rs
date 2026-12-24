use crate::ids::THE_ABYSS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// The Abyss: At the beginning of each player's upkeep, destroy target nonartifact creature that player controls of their choice. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(THE_ABYSS, "The Abyss", "{3}{B}")
        .with_supertype(mtg_engine_core::card::Supertype::World)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .not_type(CardType::Artifact)
                        .triggering_player_controls(),
                )],
                Effect::destroy_no_regeneration(Objects::Target(0)),
            )
            .targets_chosen_by(PlayerRef::Triggering)
            .with_text("At the beginning of each player's upkeep, destroy target nonartifact creature that player controls of their choice. It can't be regenerated."),
        )
}
