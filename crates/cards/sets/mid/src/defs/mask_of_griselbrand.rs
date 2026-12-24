use crate::ids::MASK_OF_GRISELBRAND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mask of Griselbrand: Equipped creature has flying and lifelink.
// Whenever equipped creature dies, you may pay X life, where X is its power. If you do, draw X cards.
// Equip {3}
pub fn card() -> CardDefinition {
    let power = || Amount::Aggregate {
        over: Objects::Triggering,
        what: Aggregate::TotalPowerAsLastExisted,
    };
    CardDefinition::equipment(MASK_OF_GRISELBRAND, "Mask of Griselbrand", "{1}{B}{B}", "{3}")
        .legendary()
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Lifelink))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Life { amount: power() },
                    then: Some(Box::new(Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: power(),
                    })),
                    otherwise: None,
                },
            )
            .with_text("Whenever equipped creature dies, you may pay X life, where X is its power. If you do, draw X cards."),
        )
}
