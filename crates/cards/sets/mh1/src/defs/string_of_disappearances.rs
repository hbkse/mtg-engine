use crate::helpers::*;
use crate::ids::STRING_OF_DISAPPEARANCES;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// String of Disappearances: Return target creature to its owner's hand. Then that creature's controller may pay {U}{U}. If the player does, they may copy this spell and may choose a new target for that copy.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STRING_OF_DISAPPEARANCES, "String of Disappearances", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            // Its controller as it left (rule 608.2h).
            Effect::may_pay_to_copy_this_spell(
                PlayerRef::ControllerOfTarget(0),
                ResolutionCost::Mana {
                    mana: cost("{U}{U}"),
                    life: 0,
                },
            ),
        ]),
    )
}
