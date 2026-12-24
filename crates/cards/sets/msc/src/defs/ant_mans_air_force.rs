use crate::ids::ANT_MANS_AIR_FORCE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Ant-Man's Air Force: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Whenever this creature attacks, up to one target creature gets -1/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANT_MANS_AIR_FORCE, "Ant-Man's Air Force", "{1}{U}", &["Insect"], 2, 1)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::this_attacks(), vec![TargetSpec::creature().optional()], Effect::pump(0, -1, 0)).with_text("Whenever this creature attacks, up to one target creature gets -1/-0 until end of turn."))
}
