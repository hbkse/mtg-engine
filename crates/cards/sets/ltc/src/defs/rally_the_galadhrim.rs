use crate::helpers::*;
use crate::ids::RALLY_THE_GALADHRIM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Rally the Galadhrim: Create a token that's a copy of target creature you control.
// Conspire (As you cast this spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it and you may choose a new target for the copy.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RALLY_THE_GALADHRIM, "Rally the Galadhrim", "{2}{G}{U}")
        .spell(
            vec![TargetSpec::object(creatures_you_control())],
            token_copy(Objects::Target(0), Default::default()),
        )
        .with_ability(Ability::conspire())
}
