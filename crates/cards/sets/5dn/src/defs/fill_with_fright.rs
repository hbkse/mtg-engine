use crate::helpers::*;
use crate::ids::FILL_WITH_FRIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Fill with Fright: Target player discards two cards. Scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FILL_WITH_FRIGHT, "Fill with Fright", "{3}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![discard_for(2, PlayerRef::Target(0)), Effect::scry(2)]),
    )
}
