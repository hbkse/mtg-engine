use crate::helpers::*;
use crate::ids::ECHO_STORM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Echo Storm: When you cast this spell, copy it for each time you've cast your commander from the command zone this game. You may choose new targets for the copies.
// Create a token that's a copy of target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ECHO_STORM, "Echo Storm", "{3}{U}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::copy_spell(Objects::Triggering)
                    .times(Amount::times_commander_cast()),
            )
            .with_text("When you cast this spell, copy it for each time you've cast your commander from the command zone this game. You may choose new targets for the copies."),
        )
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            token_copy(Objects::Target(0), Default::default()),
        )
}
