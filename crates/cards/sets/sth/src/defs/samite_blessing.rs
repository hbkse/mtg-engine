use crate::ids::SAMITE_BLESSING;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Samite Blessing: Enchant creature
// Enchanted creature has "{T}: The next time a source of your choice would deal damage to target creature this turn, prevent that damage."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SAMITE_BLESSING,
        "Samite Blessing",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                DamageShield::to(DamageTo::Target(0))
                    .next_time()
                    .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
            )
            .with_text("{T}: The next time a source of your choice would deal damage to target creature this turn, prevent that damage."),
        ),
    }))
}
