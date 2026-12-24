use crate::ids::DROGSKOL_REINFORCEMENTS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Drogskol Reinforcements: Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you attacked this combat.)
// Other Spirits you control have melee.
// Prevent all noncombat damage that would be dealt to Spirits you control.
pub fn card() -> CardDefinition {
    let spirits = || ObjectFilter::permanent().subtype("Spirit").you_control();
    CardDefinition::creature(
        DROGSKOL_REINFORCEMENTS,
        "Drogskol Reinforcements",
        "{3}{W}",
        &["Spirit", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::melee())
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: spirits().other(),
        ability: Box::new(Ability::melee()),
    }))
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: Some(false),
        to: Some(spirits()),
        to_player: None,
        from: None,
        amount: Default::default(),
        then: None,
    }))
}
