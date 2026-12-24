use crate::ids::PRECOGNITION_FIELD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

use crate::helpers::*;

// Precognition Field: You may look at the top card of your library any time.
// You may cast instant and sorcery spells from the top of your library.
// {3}: Exile the top card of your library.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRECOGNITION_FIELD, "Precognition Field", "{3}{U}")
        .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_library()
                .you_control()
                .any_type(&[
                    mtg_engine_core::card::CardType::Instant,
                    mtg_engine_core::card::CardType::Sorcery,
                ])
                .top_of_library(),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![],
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }),
            )
            .with_text("{3}: Exile the top card of your library."),
        )
}
