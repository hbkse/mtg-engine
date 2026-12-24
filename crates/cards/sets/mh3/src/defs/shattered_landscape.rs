use crate::ids::SHATTERED_LANDSCAPE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Shattered Landscape: {T}: Add {C}.
// {T}, Sacrifice this land: Search your library for a basic Mountain, Plains, or Swamp card, put it onto the battlefield tapped, then shuffle.
// Cycling {R}{W}{B} ({R}{W}{B}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(SHATTERED_LANDSCAPE, "Shattered Landscape")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::search_library(
                    ObjectFilter::basic_land_card_in_library()
                        .subtype("Mountain")
                        .subtype("Plains")
                        .subtype("Swamp"),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            )
            .with_text("{T}, Sacrifice this land: Search your library for a basic Mountain, Plains, or Swamp card, put it onto the battlefield tapped, then shuffle."),
        )
        .with_ability(Ability::cycling("{R}{W}{B}"))
}
