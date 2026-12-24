use crate::helpers::*;
use crate::ids::FURY_STORM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fury Storm: When you cast this spell, copy it for each time you've cast your commander from the command zone this game. You may choose new targets for the copies.
// Copy target instant or sorcery spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FURY_STORM, "Fury Storm", "{2}{R}{R}")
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
            vec![TargetSpec::object(instant_or_sorcery_spell())],
            Effect::copy_spell(0),
        )
}
