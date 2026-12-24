use crate::helpers::*;
use crate::ids::MAKE_MISCHIEF;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Make Mischief: Make Mischief deals 1 damage to any target. Create a 1/1 red Devil creature token. It has "When this token dies, it deals 1 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MAKE_MISCHIEF, "Make Mischief", "{2}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(1, 0),
            Effect::create_tokens(token("emn", token_ids::DEVIL), 1),
        ]),
    )
}
