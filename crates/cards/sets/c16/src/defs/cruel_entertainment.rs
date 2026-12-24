use crate::ids::CRUEL_ENTERTAINMENT;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Cruel Entertainment: Choose target player and another target player. The first player controls the second player during the second player's next turn, and the second player controls the first player during the first player's next turn.
pub fn card() -> CardDefinition {
    // Rule 724.1: the player at `who` controls the player at `whom` during that
    // player's next turn.
    let controls = |who, whom| Effect::ForAsLongAs {
        condition: ForAsLongAs::DuringNextTurn(PlayerRef::Target(whom)),
        effect: Box::new(Effect::player_gets(
            PlayerRef::Target(who),
            StaticAbility::controls_player(ControllerFilter::TargetPlayer(whom)),
        )),
    };
    CardDefinition::sorcery(CRUEL_ENTERTAINMENT, "Cruel Entertainment", "{6}{B}").spell(
        vec![
            TargetSpec::player(),
            TargetSpec::player()
                .different_from_target(0)
                .separate_word(),
        ],
        Effect::seq(vec![controls(0, 1), controls(1, 0)]),
    )
}
