use crate::ids::FONT_OF_MAGIC;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Font of Magic: Instant and sorcery spells you cast cost {1} less to cast for each time you've cast a commander from the command zone this game.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FONT_OF_MAGIC, "Font of Magic", "{3}{U}").with_ability(
        Ability::Static(
            // Rule 118.7a.
            StaticAbility::CostReductionBy {
                spells: ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
                amount: Amount::CountEvents {
                    event: EventFilter::cast(
                        Who::You,
                        ObjectFilter::spell()
                            .commander()
                            .cast_from(FilterZone::Command),
                    ),
                    window: Window::ThisGame,
                },
            },
        ),
    )
}
