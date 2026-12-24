use crate::helpers::*;
use crate::ids::VISIONS_OF_PHYREXIA;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, PlayUntil};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Visions of Phyrexia: At the beginning of your upkeep, exile the top card of your library. You may play that card this turn.
// At the beginning of your end step, if you didn't play a card from exile this turn, create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VISIONS_OF_PHYREXIA, "Visions of Phyrexia", "{2}{R}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                may_play_top(1, None, PlayUntil::EndOfTurn),
            )
            .with_text("At the beginning of your upkeep, exile the top card of your library. You may play that card this turn."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                // Rule 603.4: an intervening "if"; playing a card is casting
                // a spell that is one, not a copy of a card (601.2, 108.2), or
                // playing a land (305.1).
                Condition::Not(Box::new(Condition::Any(vec![
                    Condition::Happened {
                        event: EventFilter::cast(Who::You, ObjectFilter::spell().represented_by_card())
                            .from(FilterZone::Exile),
                        window: Window::ThisTurn,
                    },
                    Condition::Happened {
                        event: EventFilter::new(EventKind::LandPlayed)
                            .by(Who::You)
                            .from(FilterZone::Exile),
                        window: Window::ThisTurn,
                    },
                ]))),
                vec![],
                create_powerstones(1),
            )
            .with_text("At the beginning of your end step, if you didn't play a card from exile this turn, create a tapped Powerstone token."),
        )
}
