use crate::helpers::all_colors;
use crate::ids::A_REALM_REBORN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// A Realm Reborn: Other permanents you control have "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(A_REALM_REBORN, "A Realm Reborn", "{4}{G}{G}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent().you_control().other(),
            ability: Box::new(Ability::tap_for_mana_of_choice(&all_colors())),
        }),
    )
}
