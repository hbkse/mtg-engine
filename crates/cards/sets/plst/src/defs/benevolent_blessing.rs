use crate::helpers::*;
use crate::ids::BENEVOLENT_BLESSING;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Benevolent Blessing: Flash
// Enchant creature
// As this Aura enters, choose a color.
// Enchanted creature has protection from the chosen color. This effect doesn't remove Auras and Equipment you control that are already attached to it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BENEVOLENT_BLESSING,
        "Benevolent Blessing",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
    // Rule 702.16p: this Aura is one of them.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::ProtectionKeepingAttached {
            from: ObjectFilter::in_zone(FilterZone::Any).chosen_color(),
            keeps: ObjectFilter::permanent()
                .subtype("Aura")
                .subtype("Equipment")
                .you_control(),
            granter: None,
        }),
    }))
}
