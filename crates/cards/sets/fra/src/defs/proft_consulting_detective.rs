use crate::ids::PROFT_CONSULTING_DETECTIVE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaCost;

// Proft, Consulting Detective: Whenever you scry or surveil, you may pay {2}. If you do, put a +1/+1 counter on Proft and draw a card. (Draw after you scry or surveil.)
pub fn card() -> CardDefinition {
    {
        // Rule 118.12: "you may pay ... If you do".
        let pay_to_grow = || Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: ManaCost::parse("{2}").unwrap(),
                life: 0,
            },
            then: Some(Box::new(Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::draw(1),
            ]))),
            otherwise: None,
        };
        let text = "Whenever you scry or surveil, you may pay {2}. If you do, put a +1/+1 counter on Proft and draw a card.";
        CardDefinition::creature(
            PROFT_CONSULTING_DETECTIVE,
            "Proft, Consulting Detective",
            "{1}{U}",
            &["Human", "Detective"],
            2,
            2,
        )
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::scries(Who::You), Trigger::surveils(Who::You)]),
                vec![],
                pay_to_grow(),
            )
            .with_text(text),
        )
    }
}
