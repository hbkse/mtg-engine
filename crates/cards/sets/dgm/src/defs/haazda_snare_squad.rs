use crate::helpers::*;
use crate::ids::HAAZDA_SNARE_SQUAD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Haazda Snare Squad: Whenever this creature attacks, you may pay {W}. If you do, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAAZDA_SNARE_SQUAD,
        "Haazda Snare Squad",
        "{2}{W}",
        &["Human", "Soldier"],
        1,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{W}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::Tap(Objects::Target(0)))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may pay {W}. If you do, tap target creature an opponent controls."),
    )
}
