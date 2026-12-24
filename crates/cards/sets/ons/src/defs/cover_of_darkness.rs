use crate::ids::COVER_OF_DARKNESS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Cover of Darkness: As this enchantment enters, choose a creature type.
// Creatures of the chosen type have fear. (They can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COVER_OF_DARKNESS, "Cover of Darkness", "{1}{B}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::grant(
            ObjectFilter::creature().chosen_type(),
            Keyword::Fear,
        ))
}
