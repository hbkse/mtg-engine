use crate::helpers::*;
use crate::ids::MARK_OF_ASYLUM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Mark of Asylum: Prevent all noncombat damage that would be dealt to creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MARK_OF_ASYLUM, "Mark of Asylum", "{1}{W}").with_ability(
        Ability::Static(StaticAbility::Prevent {
            combat: Some(false),
            to: Some(creatures_you_control()),
            to_player: None,
            from: None,
            amount: Default::default(),
            then: None,
        }),
    )
}
