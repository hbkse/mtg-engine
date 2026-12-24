use crate::helpers::token_copy;
use crate::ids::QUANTUM_MISALIGNMENT;
use mtg_engine_core::ability::{CopyExceptions, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Quantum Misalignment: Create a token that's a copy of target creature you control, except it isn't legendary.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(QUANTUM_MISALIGNMENT, "Quantum Misalignment", "{4}{U}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![TargetSpec::creature().you_control()],
            token_copy(
                Objects::Target(0),
                CopyExceptions {
                    not_legendary: true,
                    ..Default::default()
                },
            ),
        )
}
