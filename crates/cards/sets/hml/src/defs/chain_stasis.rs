use crate::helpers::*;
use crate::ids::CHAIN_STASIS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chain Stasis: You may tap or untap target creature. Then that creature's controller may pay {2}{U}. If the player does, they may copy this spell and may choose a new target for that copy.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHAIN_STASIS, "Chain Stasis", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
            Effect::may_pay_to_copy_this_spell(
                PlayerRef::ControllerOfTarget(0),
                ResolutionCost::Mana {
                    mana: cost("{2}{U}"),
                    life: 0,
                },
            ),
        ]),
    )
}
