use crate::ids::GRAFTED_WARGEAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Grafted Wargear: Equipped creature gets +3/+2.
// Whenever this Equipment becomes unattached from a permanent, sacrifice that permanent.
// Equip {0} ({0}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GRAFTED_WARGEAR, "Grafted Wargear", "{3}")
.with_subtypes(&["Equipment"])
.with_ability(Ability::equip("{0}"))
.with_ability(Ability::anthem(ObjectFilter::attached(), 3, 2))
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
