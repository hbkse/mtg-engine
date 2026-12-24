use crate::helpers::*;
use crate::ids::FLIP_THE_SWITCH;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Flip the Switch: Counter target spell unless its controller pays {4}. Create a 2/2 black Zombie creature token with decayed. (It can't block. When it attacks, sacrifice it at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLIP_THE_SWITCH, "Flip the Switch", "{2}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: mtg_engine_core::effect::ResolutionCost::Mana {
                    mana: cost("{4}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
            Effect::create_tokens(token("mid", token_ids::ZOMBIE_2_2_BLACK_DECAYED), 1),
        ]),
    )
}
