use crate::ids::GRAFTED_EXOSKELETON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Grafted Exoskeleton: Equipped creature gets +2/+2 and has infect. (It deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// Whenever this Equipment becomes unattached from a permanent, sacrifice that permanent.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GRAFTED_EXOSKELETON, "Grafted Exoskeleton", "{4}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Infect))
        .with_ability(
            // Rule 603.10c: looks back.
            Ability::triggered(
                Trigger::BecomesUnattached,
                vec![],
                Effect::sacrifice(Objects::Triggering),
            )
            .with_text("Whenever this Equipment becomes unattached from a permanent, sacrifice that permanent."),
        )
}
