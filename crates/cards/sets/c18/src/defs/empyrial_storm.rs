use crate::helpers::*;
use crate::ids::EMPYRIAL_STORM;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Empyrial Storm: When you cast this spell, copy it for each time you've cast your commander from the command zone this game.
// Create a 4/4 white Angel creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EMPYRIAL_STORM, "Empyrial Storm", "{4}{W}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::copy_spell_same_targets(Objects::Triggering)
                    .times(Amount::times_commander_cast()),
            )
            .with_text("When you cast this spell, copy it for each time you've cast your commander from the command zone this game."),
        )
        .spell(
            vec![],
            Effect::create_tokens(token("c18", token_ids::ANGEL_4_4_WHITE_FLYING), 1),
        )
}
