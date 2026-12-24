use crate::ids::ASHIOKS_REAPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ashiok's Reaper: Whenever an enchantment you control is put into a graveyard from the battlefield, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ASHIOKS_REAPER, "Ashiok's Reaper", "{3}{B}", &["Nightmare"], 3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .you_control(),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever an enchantment you control is put into a graveyard from the battlefield, draw a card."),
        )
}
