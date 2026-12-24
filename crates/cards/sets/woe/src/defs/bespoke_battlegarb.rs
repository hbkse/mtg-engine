use crate::helpers::*;
use crate::ids::BESPOKE_BATTLEGARB;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Bespoke Battlegarb: Equipped creature gets +2/+0.
// Celebration — At the beginning of combat on your turn, if two or more nonland permanents entered the battlefield under your control this turn, attach this Equipment to up to one target creature you control.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BESPOKE_BATTLEGARB, "Bespoke Battlegarb", "{1}{R}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                celebration(),
                vec![TargetSpec::object(creatures_you_control()).optional()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("Celebration — At the beginning of combat on your turn, if two or more nonland permanents entered the battlefield under your control this turn, attach this Equipment to up to one target creature you control."),
        )
}
