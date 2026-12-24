use crate::helpers::*;
use crate::ids::RITE_OF_OBLIVION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rite of Oblivion: As an additional cost to cast this spell, sacrifice a nonland permanent.
// Exile target nonland permanent.
// Flashback {2}{W}{B} (You may cast this card from your graveyard for its flashback cost and any additional costs. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RITE_OF_OBLIVION, "Rite of Oblivion", "{W}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            nonland_permanent().you_control(),
        )))
        .with_ability(Ability::flashback("{2}{W}{B}"))
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::exile(Objects::Target(0)),
        )
}
