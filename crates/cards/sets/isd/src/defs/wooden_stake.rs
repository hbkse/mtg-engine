use crate::ids::WOODEN_STAKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wooden Stake: Equipped creature gets +1/+0.
// Whenever equipped creature blocks or becomes blocked by a Vampire, destroy that creature. It can't be regenerated.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(WOODEN_STAKE, "Wooden Stake", "{2}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(
            // Rule 603.7c.
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::Blocks {
                        what: ObjectFilter::attached(),
                        each_creature: true,
                        blocked: Some(ObjectFilter::creature().subtype("Vampire")),
                    },
                    Trigger::BecomesBlocked {
                        what: ObjectFilter::attached(),
                        each_creature: true,
                        by: Some(ObjectFilter::creature().subtype("Vampire")),
                    },
                ]),
                vec![],
                Effect::destroy_no_regeneration(Objects::Triggering),
            )
            .with_text("Whenever equipped creature blocks or becomes blocked by a Vampire, destroy that creature. It can't be regenerated."),
        )
}
