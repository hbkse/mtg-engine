use crate::ids::ENERGY_FIELD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Energy Field: Prevent all damage that would be dealt to you by sources you don't control. When a card is put into your graveyard from anywhere, sacrifice this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ENERGY_FIELD, "Energy Field", "{1}{U}")
        // Rule 609.7c.
        .with_ability(Ability::Static(
            mtg_engine_core::ability::StaticAbility::Prevent {
                combat: None,
                to: None,
                to_player: Some(mtg_engine_core::ability::Who::You),
                from: Some(
                    ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any)
                        .opponent_controls(),
                ),
                amount: Default::default(),
                then: None,
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::card_in_graveyard().you_control().token(false),
                    mtg_engine_core::target::FilterZone::Any,
                ),
                vec![],
                Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
            )
            .with_text(
                "When a card is put into your graveyard from anywhere, sacrifice this enchantment.",
            ),
        )
}
