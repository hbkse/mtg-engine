use crate::ids::CANOPY_COVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Canopy Cover: Enchant creature
// Enchanted creature can't be blocked except by creatures with flying or reach.
// Enchanted creature can't be the target of spells or abilities your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CANOPY_COVER,
        "Canopy Cover",
        "{1}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature()
                .without_keyword(Keyword::Flying)
                .without_keyword(Keyword::Reach),
        ),
    }))
    // Rule 115.1 (ruling: not hexproof): "your opponents" are this Aura's
    // controller's, whoever controls the creature.
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: ObjectFilter::attached(),
        spells: Some(ObjectFilter::spell().opponent_controls()),
        abilities: Some(ObjectFilter::in_zone(FilterZone::Any).opponent_controls()),
    }))
}
