use crate::helpers::*;
use crate::ids::AID_FROM_THE_COWL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::FilterZone;

// Aid from the Cowl: Revolt — At the beginning of your end step, if a permanent left the battlefield under your control this turn, reveal the top card of your library. If it's a permanent card, you may put it onto the battlefield. Otherwise, you may put it on the bottom of your library.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(mtg_engine_core::effect::Amount::Fixed(1)),
    };
    CardDefinition::enchantment(AID_FROM_THE_COWL, "Aid from the Cowl", "{3}{G}{G}")
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                revolt(),
                vec![],
                Effect::seq(vec![
                    // Rule 701.20a: every player sees the card.
                    Effect::Reveal(top()),
                    Effect::if_else(
                    Condition::Matches {
                        what: top(),
                        filter: permanent_card(FilterZone::Library),
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::put_onto_battlefield(top())),
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::PutIntoLibrary {
                            what: top(),
                            position: LibraryPosition::Bottom,
                        }),
                    },
                    ),
                ]),
            )
            .with_text("Revolt — At the beginning of your end step, if a permanent left the battlefield under your control this turn, reveal the top card of your library. If it's a permanent card, you may put it onto the battlefield. Otherwise, you may put it on the bottom of your library."),
        )
}
