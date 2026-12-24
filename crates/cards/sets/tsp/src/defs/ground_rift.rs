use crate::ids::GROUND_RIFT;
use mtg_engine_core::ability::{Ability, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ground Rift: Target creature without flying can't block this turn.
// Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GROUND_RIFT, "Ground Rift", "{R}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().without_keyword(Keyword::Flying),
            )],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_ability(Ability::storm())
}
