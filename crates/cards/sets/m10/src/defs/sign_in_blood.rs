use crate::helpers::*;
use crate::ids::SIGN_IN_BLOOD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Sign in Blood: Target player draws two cards and loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SIGN_IN_BLOOD, "Sign in Blood", "{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
            lose(2, PlayerRef::Target(0)),
        ]),
    )
}
