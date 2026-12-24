use crate::helpers::*;
use crate::ids::MARTYR_OF_FROST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Martyr of Frost: {2}, Reveal X blue cards from your hand, Sacrifice this creature: Counter target spell unless its controller pays {X}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARTYR_OF_FROST, "Martyr of Frost", "{U}", &["Human", "Wizard"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    // Rule 107.3a: X is the number of cards revealed.
                    Cost::reveal_x_cards(ObjectFilter::card_in_hand().you_own().color(Color::Blue)),
                    Cost::SacrificeThis,
                ],
                vec![TargetSpec::spell()],
                Effect::PayOrElse {
                    payer: PlayerRef::ControllerOfTarget(0),
                    cost: ResolutionCost::ManaAmount { amount: Amount::X },
                    then: None,
                    otherwise: Some(Box::new(Effect::counter(0))),
                },
            )
            .with_text("{2}, Reveal X blue cards from your hand, Sacrifice this creature: Counter target spell unless its controller pays {X}."),
        )
}
