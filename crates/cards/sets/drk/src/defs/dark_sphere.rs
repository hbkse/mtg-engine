use crate::ids::DARK_SPHERE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Dark Sphere: {T}, Sacrifice this artifact: The next time a source of your choice would deal damage to you this turn, prevent half that damage, rounded down.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DARK_SPHERE, "Dark Sphere", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![],
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .next_time()
                .half()
                .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
        )
        .with_text("{T}, Sacrifice this artifact: The next time a source of your choice would deal damage to you this turn, prevent half that damage, rounded down."),
    )
}
