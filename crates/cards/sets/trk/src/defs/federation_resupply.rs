use crate::ids::FEDERATION_RESUPPLY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Federation Resupply: Search your library for an Aura, Equipment, or Spacecraft card, reveal it, put it into your hand, then shuffle.
// Beam me up {3}{W} (You may cast this card from your graveyard for {3}{W} if you also return a creature you control to its owner's hand. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FEDERATION_RESUPPLY, "Federation Resupply", "{1}{W}")
        .spell(
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::card_in_library().subtype("Aura"),
                    ObjectFilter::card_in_library().subtype("Equipment"),
                    ObjectFilter::card_in_library().subtype("Spacecraft"),
                ]),
                1,
                CardDestination::Hand,
            ),
        )
        .with_ability(Ability::beam_me_up("{3}{W}"))
}
