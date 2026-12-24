use crate::helpers::*;
use crate::ids::KOR_CAUSE_OF_VENGEANCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Kor, Cause of Vengeance: Whenever you attack, you may sacrifice another creature. If you do, draw a card, then Klingons and Warriors you control get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOR_CAUSE_OF_VENGEANCE,
        "Kor, Cause of Vengeance",
        "{1}{R}{W}{B}",
        &["Klingon", "Warrior", "Officer"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: creatures_you_control().other(),
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::draw(1),
                    Effect::pump(
                        Objects::Matching(
                            ObjectFilter::permanent()
                                .subtype("Klingon")
                                .subtype("Warrior")
                                .you_control(),
                        ),
                        2,
                        2,
                    ),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever you attack, you may sacrifice another creature. If you do, draw a card, then Klingons and Warriors you control get +2/+2 until end of turn."),
    )
}
