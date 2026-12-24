use crate::ids::SPECTRA_WARD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Spectra Ward: Enchant creature
// Enchanted creature gets +2/+2 and has protection from each color. This effect doesn't remove Auras. (It can't be blocked, targeted, or dealt damage by anything that's white, blue, black, red, or green.)
// Rules 702.16i (from each color: one filter, any color) and
// 702.16n (Auras stay attached).
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPECTRA_WARD,
        "Spectra Ward",
        "{3}{W}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::ProtectionKeepingAuras {
            from: Color::ALL
                .iter()
                .fold(ObjectFilter::in_zone(FilterZone::Any), |f, c| f.color(*c)),
            keeps: ObjectFilter::in_zone(FilterZone::Any).subtype("Aura"),
        }),
    }))
}
