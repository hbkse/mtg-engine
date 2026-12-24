use crate::ids::KULRATH_KNIGHT;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Kulrath Knight: Flying
// Wither (This deals damage to creatures in the form of -1/-1 counters.)
// Creatures your opponents control with counters on them can't attack or block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KULRATH_KNIGHT,
        "Kulrath Knight",
        "{3}{B/R}{B/R}",
        &["Elemental", "Knight"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Wither])
    // Counters of any kind (rulings).
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature()
            .opponent_controls()
            .with_any_counter(),
        restriction: Restriction::CantAttackOrBlock,
    }))
}
