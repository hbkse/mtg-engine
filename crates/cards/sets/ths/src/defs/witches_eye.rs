use crate::helpers::*;
use crate::ids::WITCHES_EYE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Witches' Eye: Equipped creature has "{1}, {T}: Scry 1."
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(WITCHES_EYE, "Witches' Eye", "{1}", "{1}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(vec![mana("{1}"), Cost::Tap], vec![], Effect::scry(1))
                    .with_text("{1}, {T}: Scry 1."),
            ),
        }),
    )
}
