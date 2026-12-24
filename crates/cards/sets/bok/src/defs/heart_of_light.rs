use crate::ids::HEART_OF_LIGHT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Heart of Light: Enchant creature (Target a creature as you cast this. This card enters attached to that creature.)
// Prevent all damage that would be dealt to and dealt by enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        HEART_OF_LIGHT,
        "Heart of Light",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    // Rule 615.1a: prevention effects, combat and noncombat damage alike.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: None,
        to: Some(ObjectFilter::attached()),
        from: None,
        to_player: None,
        amount: Default::default(),
    }))
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: None,
        to: None,
        from: Some(ObjectFilter::attached()),
        to_player: None,
        amount: Default::default(),
    }))
}
