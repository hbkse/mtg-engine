use crate::helpers::*;
use crate::ids::TREETOP_DEFENSE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Treetop Defense: Cast this spell only during the declare attackers step and only if you've been attacked this step.
// Creatures you control gain reach until end of turn. (They can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TREETOP_DEFENSE, "Treetop Defense", "{1}{G}")
        .with_ability(cast_only_if_attacked_this_step())
        .spell(
            vec![],
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Reach),
        )
}
