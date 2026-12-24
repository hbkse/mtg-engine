use crate::helpers::*;
use crate::ids::SEE_DOUBLE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// See Double: This spell can't be copied.
// Choose one. If an opponent has eight or more cards in their graveyard, you may choose both instead.
// • Copy target spell. You may choose new targets for the copy. (A copy of a permanent spell becomes a token.)
// • Create a token that's a copy of target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEE_DOUBLE, "See Double", "{2}{U}{U}")
        .with_ability(Ability::Static(StaticAbility::CantBeCopied))
        .modal(vec![
            (vec![TargetSpec::spell()], Effect::copy_spell(0)),
            (
                vec![TargetSpec::creature()],
                token_copy(Objects::Target(0), Default::default()),
            ),
        ])
        // Rule 700.2d: "you may choose both instead".
        .choosing_more_if(opponent_has_eight_in_graveyard(), 1, 2)
}
