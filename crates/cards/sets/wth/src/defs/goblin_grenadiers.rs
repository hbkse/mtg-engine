use crate::ids::GOBLIN_GRENADIERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Grenadiers: Whenever this creature attacks and isn't blocked, you may sacrifice it. If you do, destroy target creature and target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_GRENADIERS,
        "Goblin Grenadiers",
        "{3}{R}",
        &["Goblin"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![
                TargetSpec::creature(),
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                    .separate_word(),
            ],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::attached_self(),
                },
                then: Some(Box::new(Effect::Destroy(Objects::EachTarget))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks and isn't blocked, you may sacrifice it. If you do, destroy target creature and target land."),
    )
}
