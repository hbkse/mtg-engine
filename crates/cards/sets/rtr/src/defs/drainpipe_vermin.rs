use crate::helpers::*;
use crate::ids::DRAINPIPE_VERMIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Drainpipe Vermin: When this creature dies, you may pay {B}. If you do, target player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRAINPIPE_VERMIN, "Drainpipe Vermin", "{B}", &["Rat"], 1, 1)
        .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::player()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{B}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::Discard {
                    player: PlayerRef::Target(0),
                    count: Some(Amount::Fixed(1)),
                })),
                otherwise: None,
            },
        )
        .with_text(
            "When this creature dies, you may pay {B}. If you do, target player discards a card.",
        ),
    )
}
