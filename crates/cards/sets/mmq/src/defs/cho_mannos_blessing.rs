use crate::helpers::*;
use crate::ids::CHO_MANNOS_BLESSING;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Cho-Manno's Blessing: Flash
// Enchant creature
// As this Aura enters, choose a color.
// Enchanted creature has protection from the chosen color. This effect doesn't remove this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CHO_MANNOS_BLESSING,
        "Cho-Manno's Blessing",
        "{W}{W}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
    // Rule 702.16n: only this Aura stays attached despite it.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::ProtectionKeepingAuras {
            from: ObjectFilter::in_zone(FilterZone::Any).chosen_color(),
            keeps: ObjectFilter::attached_self(),
        }),
    }))
}
