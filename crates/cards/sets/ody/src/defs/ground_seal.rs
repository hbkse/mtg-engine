use crate::ids::GROUND_SEAL;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ground Seal: When this enchantment enters, draw a card.
// Cards in graveyards can't be the targets of spells or abilities.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GROUND_SEAL, "Ground Seal", "{1}{G}")
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], Effect::draw(1))
                .with_text("When this enchantment enters, draw a card."),
        )
        .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
            filter: ObjectFilter::card_in_graveyard(),
            spells: Some(ObjectFilter::spell()),
            abilities: Some(ObjectFilter::in_zone(FilterZone::Any)),
        }))
}
