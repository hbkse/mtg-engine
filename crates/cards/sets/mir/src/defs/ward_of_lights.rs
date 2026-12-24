use crate::helpers::*;
use crate::ids::WARD_OF_LIGHTS;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ward of Lights: You may cast this spell as though it had flash. If you cast it any time a sorcery couldn't have been cast, the controller of the permanent it becomes sacrifices it at the beginning of the next cleanup step.
// Enchant creature
// As this Aura enters, choose a color.
// Enchanted creature has protection from the chosen color. This effect doesn't remove this Aura.
pub fn card() -> CardDefinition {
    flash_until_cleanup(CardDefinition::aura(
        WARD_OF_LIGHTS,
        "Ward of Lights",
        "{W}{W}",
        ObjectFilter::creature(),
    ))
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::ProtectionKeepingAuras {
            from: ObjectFilter::in_zone(FilterZone::Any).chosen_color(),
            keeps: ObjectFilter::attached_self(),
        }),
    }))
}
