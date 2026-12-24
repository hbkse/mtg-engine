use crate::ids::WHEEL_OF_SUN_AND_MOON;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Wheel of Sun and Moon: Enchant player
// If a card would be put into enchanted player's graveyard from anywhere, instead that card is revealed and put on the bottom of that player's library.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        WHEEL_OF_SUN_AND_MOON,
        "Wheel of Sun and Moon",
        "{G/W}{G/W}",
        ControllerFilter::Any,
    )
    // Rules 614.1a / 701.20a / 108.2: cards only (no tokens, no copies of
    // spells); several at once go on the bottom together in the order
    // their owner chooses (401.4).
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::in_zone(FilterZone::Any)
                .represented_by_card()
                .owned_by(ControllerFilter::EnchantedPlayer),
        },
        instead: Instead::Reveal(Box::new(Instead::PutOnBottomOfLibrary)),
    }))
}
