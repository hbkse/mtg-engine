use crate::helpers::*;
use crate::ids::NO_WAY_OUT;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// No Way Out: Target opponent discards two cards. You create a 2/2 black Zombie creature token with decayed.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NO_WAY_OUT, "No Way Out", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(Amount::Fixed(2)),
            },
            Effect::create_tokens(token("mid", token_ids::ZOMBIE_2_2_BLACK_DECAYED), 1),
        ]),
    )
}
