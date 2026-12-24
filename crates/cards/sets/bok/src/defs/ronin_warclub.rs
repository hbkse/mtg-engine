use crate::helpers::*;
use crate::ids::RONIN_WARCLUB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Ronin Warclub: Equipped creature gets +2/+1.
// Whenever a creature you control enters, attach this Equipment to that creature.
// Equip {5} ({5}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RONIN_WARCLUB, "Ronin Warclub", "{3}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{5}"))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control()),
                vec![],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Triggering,
                },
            )
            .with_text(
                "Whenever a creature you control enters, attach this Equipment to that creature.",
            ),
        )
}
