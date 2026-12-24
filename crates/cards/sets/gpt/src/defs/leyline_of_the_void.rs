use crate::ids::LEYLINE_OF_THE_VOID;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Leyline of the Void: If this card is in your opening hand, you may begin the game with it on the battlefield.
// If a card would be put into an opponent's graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LEYLINE_OF_THE_VOID, "Leyline of the Void", "{2}{B}{B}")
        .with_ability(Ability::Static(
            StaticAbility::may_begin_game_on_battlefield(),
        ))
        // Rule 614.1a: "exile it instead" (a card: not a token).
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any)
                    .owned_by(ControllerFilter::Opponent)
                    .represented_by_card(),
            },
            instead: Instead::Exile,
        }))
}
