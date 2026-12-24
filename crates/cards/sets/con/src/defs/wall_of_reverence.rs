use crate::helpers::*;
use crate::ids::WALL_OF_REVERENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wall of Reverence: Defender, flying
// At the beginning of your end step, you may gain life equal to the power of target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_REVERENCE, "Wall of Reverence", "{3}{W}", &["Spirit", "Wall"], 1, 6)
        .with_keywords(&[Keyword::Defender, Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![TargetSpec::object(creatures_you_control())],
                Effect::Optional {
                    effect: Box::new(Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::Power,
                        },
                    }),
                },
            )
            .with_text("At the beginning of your end step, you may gain life equal to the power of target creature you control."),
        )
}
