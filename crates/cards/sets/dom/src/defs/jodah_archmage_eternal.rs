use crate::helpers::*;
use crate::ids::JODAH_ARCHMAGE_ETERNAL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Jodah, Archmage Eternal: Flying
// You may pay {W}{U}{B}{R}{G} rather than pay the mana cost for spells you cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JODAH_ARCHMAGE_ETERNAL,
        "Jodah, Archmage Eternal",
        "{1}{U}{R}{W}",
        &["Human", "Wizard"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::SpellAlternativeCost {
        spells: ObjectFilter::in_zone(FilterZone::Any),
        cost: cost("{W}{U}{B}{R}{G}"),
        once_each_turn: false,
        casters: mtg_engine_core::ability::Who::You,
        x_is: None,
        other: vec![],
        as_though_flash: false,
    }))
}
