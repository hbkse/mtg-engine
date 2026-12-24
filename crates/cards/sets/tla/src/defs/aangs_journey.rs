use crate::helpers::*;
use crate::ids::AANGS_JOURNEY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Aang's Journey: Kicker {2} (You may pay an additional {2} as you cast this spell.)
// Search your library for a basic land card. If this spell was kicked, instead search your library for a basic land card and a Shrine card. Reveal those cards, put them into your hand, then shuffle.
// You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AANGS_JOURNEY, "Aang's Journey", "{2}")
        .with_subtypes(&["Lesson"])
        .with_ability(Ability::kicker("{2}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::if_else(
                    Condition::Kicked,
                    Effect::search_library_for_each(
                        vec![
                            ObjectFilter::basic_land_card_in_library(),
                            ObjectFilter::card_in_library().subtype("Shrine"),
                        ],
                        CardDestination::Hand,
                    ),
                    search_basic_lands(1, CardDestination::Hand),
                ),
                Effect::gain_life(2),
            ]),
        )
}
