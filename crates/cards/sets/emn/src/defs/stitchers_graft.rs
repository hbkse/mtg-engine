use crate::ids::STITCHERS_GRAFT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Stitcher's Graft: Equipped creature gets +3/+3.
// Whenever equipped creature attacks, it doesn't untap during its controller's next untap step.
// Whenever this Equipment becomes unattached from a permanent, sacrifice that permanent.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(STITCHERS_GRAFT, "Stitcher's Graft", "{1}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::doesnt_untap_during_next_untap_step(Objects::Triggering, None),
            )
            .with_text("Whenever equipped creature attacks, it doesn't untap during its controller's next untap step."),
        )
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
