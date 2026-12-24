use crate::ids::ROAMERS_ROUTINE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Roamer's Routine: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// Harmonize {4}{G} (You may cast this card from your graveyard for its harmonize cost. You may tap a creature you control to reduce that cost by {X}, where X is its power. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROAMERS_ROUTINE, "Roamer's Routine", "{2}{G}")
        .spell(
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::basic_land_card_in_library(),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::BattlefieldTapped,
            },
        )
        .with_ability(Ability::harmonize("{4}{G}"))
}
