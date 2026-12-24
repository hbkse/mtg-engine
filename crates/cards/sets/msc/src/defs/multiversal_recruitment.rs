use crate::helpers::*;
use crate::ids::MULTIVERSAL_RECRUITMENT;
use mtg_engine_core::ability::{Ability, CopyExceptions};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Multiversal Recruitment: Create a token that's a copy of target creature you control, except it isn't legendary.
// Flashback {5}{U}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MULTIVERSAL_RECRUITMENT, "Multiversal Recruitment", "{3}{U}")
        .spell(
            vec![TargetSpec::object(creatures_you_control())],
            token_copy(
                Objects::Target(0),
                CopyExceptions {
                    not_legendary: true,
                    ..Default::default()
                },
            ),
        )
        .with_ability(Ability::flashback("{5}{U}{U}"))
}
