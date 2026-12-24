use crate::helpers::*;
use crate::ids::RICOCHET_TRAP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Ricochet Trap: If an opponent cast a blue spell this turn, you may pay {R} rather than pay this spell's mana cost.
// Change the target of target spell with a single target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RICOCHET_TRAP, "Ricochet Trap", "{3}{R}")
        .with_subtypes(&["Trap"])
        .with_ability(Ability::AlternativeCost {
            cost: cost("{R}"),
            condition: Some(Condition::happened_this_turn(EventFilter::cast(
                Who::Opponent,
                ObjectFilter::spell().color(Color::Blue),
            ))),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::spell().with_single_target(),
            )],
            Effect::change_target(0),
        )
}
