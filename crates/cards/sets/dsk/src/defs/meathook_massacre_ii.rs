use crate::ids::MEATHOOK_MASSACRE_II;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Meathook Massacre II: When Meathook Massacre II enters, each player sacrifices X creatures of their choice.
// Whenever a creature you control dies, you may pay 3 life. If you do, return that card under your control with a finality counter on it.
// Whenever a creature an opponent controls dies, they may pay 3 life. If they don't, return that card under your control with a finality counter on it.
pub fn card() -> CardDefinition {
    let finality_return = || Effect::PutOntoBattlefield {
        what: Objects::Triggering,
        owner_controls: false,
        under: None,
        attached_to: None,
        tapped: false,
        counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
    };
    CardDefinition::enchantment(MEATHOOK_MASSACRE_II, "Meathook Massacre II", "{X}{X}{B}{B}{B}{B}")
        .legendary()
        .with_ability(
            // Rule 107.3m: X is the value it was cast with.
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachPlayer,
                    filter: ObjectFilter::creature(),
                    count: Amount::X,
                },
            )
            .with_text("When Meathook Massacre II enters, each player sacrifices X creatures of their choice."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().you_control()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Life {
                        amount: Amount::Fixed(3),
                    },
                    then: Some(Box::new(finality_return())),
                    otherwise: None,
                },
            )
            .with_text("Whenever a creature you control dies, you may pay 3 life. If you do, return that card under your control with a finality counter on it."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().opponent_controls()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Triggering,
                    cost: ResolutionCost::Life {
                        amount: Amount::Fixed(3),
                    },
                    then: None,
                    otherwise: Some(Box::new(finality_return())),
                },
            )
            .with_text("Whenever a creature an opponent controls dies, they may pay 3 life. If they don't, return that card under your control with a finality counter on it."),
        )
}
