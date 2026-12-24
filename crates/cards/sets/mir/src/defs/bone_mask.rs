use crate::helpers::*;
use crate::ids::BONE_MASK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Bone Mask: {2}, {T}: The next time a source of your choice would deal damage to you this turn, prevent that damage. Exile cards from the top of your library equal to the damage prevented this way.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BONE_MASK, "Bone Mask", "{4}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::prevent_next_from_chosen_source(
                ObjectFilter::in_zone(FilterZone::Any),
                Some(Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::EventAmount),
                })),
            ),
        )
        .with_text("{2}, {T}: The next time a source of your choice would deal damage to you this turn, prevent that damage. Exile cards from the top of your library equal to the damage prevented this way."),
    )
}
