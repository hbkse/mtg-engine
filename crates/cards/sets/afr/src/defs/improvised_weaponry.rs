use crate::helpers::token;
use crate::ids::IMPROVISED_WEAPONRY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Improvised Weaponry: Improvised Weaponry deals 2 damage to any target. Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IMPROVISED_WEAPONRY, "Improvised Weaponry", "{2}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(2, 0),
            Effect::create_tokens(token("afr", token_ids::TREASURE), 1),
        ]),
    )
}
