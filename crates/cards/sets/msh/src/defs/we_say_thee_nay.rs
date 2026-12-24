use crate::helpers::*;
use crate::ids::WE_SAY_THEE_NAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// We Say Thee Nay!: Teamwork 2 (As an additional cost to cast this spell, you may tap any number of creatures you control with total power 2 or more.)
// Counter target spell unless its controller pays {2}. Counter that spell unless its controller pays {4} instead if this spell was cast using teamwork.
pub fn card() -> CardDefinition {
    // Rule 118.12: "unless its controller pays".
    let counter_unless = |c: &str| Effect::PayOrElse {
        payer: PlayerRef::ControllerOfTarget(0),
        cost: ResolutionCost::Mana {
            mana: cost(c),
            life: 0,
        },
        then: None,
        otherwise: Some(Box::new(Effect::counter(0))),
    };
    CardDefinition::instant(WE_SAY_THEE_NAY, "We Say Thee Nay!", "{1}{U}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::teamwork(2))
        .spell(
            vec![TargetSpec::spell()],
            Effect::if_else(
                Condition::CastUsingTeamwork,
                counter_unless("{4}"),
                counter_unless("{2}"),
            ),
        )
}
