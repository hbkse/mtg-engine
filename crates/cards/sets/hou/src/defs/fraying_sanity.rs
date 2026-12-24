use crate::ids::FRAYING_SANITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::Window;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Fraying Sanity: Enchant player
// At the beginning of each end step, enchanted player mills X cards, where X is the number of cards put into their graveyard from anywhere this turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        FRAYING_SANITY,
        "Fraying Sanity",
        "{2}{U}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::Mill {
                player: PlayerRef::EnchantedPlayer,
                count: Amount::CountEvents {
                    event: EventFilter::new(EventKind::ZoneChange)
                        .to(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .represented_by_card()
                                .owned_by(ControllerFilter::EnchantedPlayer),
                        ),
                    window: Window::ThisTurn,
                },
            },
        )
        .with_text("At the beginning of each end step, enchanted player mills X cards, where X is the number of cards put into their graveyard from anywhere this turn."),
    )
}
