use crate::ids::SILUNDI_VISION_SILUNDI_ISLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Silundi Vision: Look at the top six cards of your library. You may reveal an instant or sorcery card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// // Silundi Isle: This land enters tapped.
// {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SILUNDI_VISION_SILUNDI_ISLE, "Silundi Vision", "{2}{U}")
        .spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(6),
                filter: ObjectFilter::card_in_library()
                    .any_type(&[CardType::Instant, CardType::Sorcery]),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_modal_back_face(
            CardDefinition::land(SILUNDI_VISION_SILUNDI_ISLE, "Silundi Isle")
                .with_ability(Ability::enters_tapped())
                .with_ability(Ability::tap_for_mana(ManaType::Blue)),
        )
}
