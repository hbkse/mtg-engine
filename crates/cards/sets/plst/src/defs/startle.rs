use crate::helpers::*;
use crate::ids::STARTLE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Startle: Target creature gets -2/-0 until end of turn. Create a 2/2 black Zombie creature token with decayed. (It can't block. When it attacks, sacrifice it at end of combat.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STARTLE, "Startle", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, -2, 0),
            Effect::create_tokens(token("mid", token_ids::ZOMBIE_2_2_BLACK_DECAYED), 1),
            Effect::draw(1),
        ]),
    )
}
