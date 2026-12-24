use crate::helpers::*;
use crate::ids::QUASIDUPLICATE;
use mtg_engine_core::ability::{Ability, CopyExceptions};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Quasiduplicate: Create a token that's a copy of target creature you control.
// Jump-start (You may cast this card from your graveyard by discarding a card in addition to paying its other costs. Then exile this card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(QUASIDUPLICATE, "Quasiduplicate", "{1}{U}{U}")
        .with_ability(Ability::jump_start())
        .spell(
            vec![TargetSpec::creature().you_control()],
            token_copy(Objects::Target(0), CopyExceptions::default()),
        )
}
