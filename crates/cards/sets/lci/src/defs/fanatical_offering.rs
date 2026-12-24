use crate::helpers::*;
use crate::ids::FANATICAL_OFFERING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Fanatical Offering: As an additional cost to cast this spell, sacrifice an artifact or creature.
// Draw two cards and create a Map token. (It's an artifact with "{1}, {T}, Sacrifice this token: Target creature you control explores. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(FANATICAL_OFFERING, "Fanatical Offering", "{1}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            artifact_or_creature().you_control(),
        )))
        .spell(
            vec![],
            Effect::seq(vec![Effect::draw(2), create_maps(Amount::Fixed(1))]),
        )
}
