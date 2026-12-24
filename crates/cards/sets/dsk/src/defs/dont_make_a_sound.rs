use crate::helpers::*;
use crate::ids::DONT_MAKE_A_SOUND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Don't Make a Sound: Counter target spell unless its controller pays {2}. If they do, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DONT_MAKE_A_SOUND, "Don't Make a Sound", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        // Rule 118.12: "unless its controller pays"; the surveil is the
        // spell's controller's (the caster's).
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::Mana {
                mana: cost("{2}"),
                life: 0,
            },
            then: Some(Box::new(Effect::surveil(2))),
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
