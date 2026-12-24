use crate::helpers::*;
use crate::ids::FECUND_GREENSHELL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Fecund Greenshell: Reach
// As long as you control ten or more lands, creatures you control get +2/+2.
// Whenever this creature or another creature you control with toughness greater than its power enters, look at the top card of your library. If it's a land card, you may put it onto the battlefield tapped. Otherwise, put it into your hand.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    let land = || ObjectFilter::card_in_library().with_type(CardType::Land);
    CardDefinition::creature(
        FECUND_GREENSHELL,
        "Fecund Greenshell",
        "{3}{G}{G}",
        &["Elemental", "Turtle"],
        4,
        6,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(self_static(
        control_at_least(ObjectFilter::permanent().with_type(CardType::Land), 10),
        StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(
        Ability::triggered(
            // "With toughness greater than its power" qualifies only
            // "another creature": this creature triggers it whatever its P/T.
            Trigger::enters(creatures_you_control().any_of(vec![
                ObjectFilter::attached_self(),
                creatures_you_control().toughness_above_power(),
            ])),
            vec![],
            Effect::seq(vec![
                Effect::LookAt {
                    what: top(),
                    player: PlayerRef::Controller,
                },
                Effect::if_else(
                    Condition::Matches {
                        what: top(),
                        filter: land(),
                    },
                    // The card's ruling: a land not put onto the battlefield
                    // goes to your hand ("otherwise"), never stays on top.
                    Effect::ChoiceOf(vec![
                        Effect::ReturnToHand(top()),
                        Effect::PutOntoBattlefield {
                            what: top(),
                            owner_controls: false,
                            tapped: true,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        },
                    ]),
                    Effect::ReturnToHand(top()),
                ),
            ]),
        )
        .with_text("Whenever this creature or another creature you control with toughness greater than its power enters, look at the top card of your library. If it's a land card, you may put it onto the battlefield tapped. Otherwise, put it into your hand."),
    )
}
