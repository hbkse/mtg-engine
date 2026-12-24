use crate::ids::MARBLE_TITAN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Marble Titan: Creatures with power 3 or greater don't untap during their controllers' untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARBLE_TITAN, "Marble Titan", "{3}{W}", &["Giant"], 3, 3).with_ability(
        // Rule 502.3: judged as each untap step's untap happens.
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().min_power(3),
            restriction: Restriction::DoesntUntap,
        }),
    )
}
