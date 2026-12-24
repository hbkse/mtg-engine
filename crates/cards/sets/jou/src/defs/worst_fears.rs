use crate::ids::WORST_FEARS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Worst Fears: You control target player during that player's next turn. Exile Worst Fears. (You see all cards that player could see and make all decisions for them.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WORST_FEARS, "Worst Fears", "{7}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::control_player(0, ForAsLongAs::DuringNextTurn(PlayerRef::Target(0))),
            Effect::exile(Objects::This),
        ]),
    )
}
