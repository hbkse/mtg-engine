use crate::helpers::*;
use crate::ids::GHOULISH_PROCESSION;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Ghoulish Procession: Whenever one or more nontoken creatures die, create a 2/2 black Zombie creature token with decayed. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GHOULISH_PROCESSION, "Ghoulish Procession", "{1}{B}").with_ability(
        Ability::triggered_once_per_turn(
            Trigger::OneOrMore(EventFilter::dies(ObjectFilter::creature().token(false))),
            vec![],
            Effect::create_tokens(token("mid", token_ids::ZOMBIE_2_2_BLACK_DECAYED), 1),
        )
        .with_text("Whenever one or more nontoken creatures die, create a 2/2 black Zombie creature token with decayed. This ability triggers only once each turn."),
    )
}
