use crate::helpers::*;
use crate::ids::PATCHWORK_BANNER;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Patchwork Banner: As this artifact enters, choose a creature type.
// Creatures you control of the chosen type get +1/+1.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PATCHWORK_BANNER, "Patchwork Banner", "{3}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::anthem(
            ObjectFilter::creature().you_control().chosen_type(),
            1,
            1,
        ))
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
