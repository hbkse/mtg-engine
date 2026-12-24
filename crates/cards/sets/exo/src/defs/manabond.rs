use crate::helpers::*;
use crate::ids::MANABOND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Manabond: At the beginning of your end step, you may reveal your hand and put all land cards from it onto the battlefield. If you do, discard your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MANABOND, "Manabond", "{G}").with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Reveal(Objects::Matching(
                        ObjectFilter::card_in_hand().you_control(),
                    )),
                    Effect::PutOntoBattlefield {
                        what: Objects::Matching(
                            ObjectFilter::card_in_hand()
                                .you_control()
                                .with_type(CardType::Land),
                        ),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    },
                ])),
            },
        )
        .with_text("At the beginning of your end step, you may reveal your hand and put all land cards from it onto the battlefield. If you do, discard your hand."),
    )
}
