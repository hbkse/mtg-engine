use crate::helpers::*;
use crate::ids::SHOW_OF_CONFIDENCE;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Show of Confidence: When you cast this spell, copy it for each other instant and sorcery spell you've cast this turn. You may choose new targets for the copies.
// Put a +1/+1 counter on target creature. It gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHOW_OF_CONFIDENCE, "Show of Confidence", "{1}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::copy_spell(Objects::Triggering).times(Amount::Plus(
                    Box::new(Amount::spells_cast_this_turn(instant_or_sorcery_spell())),
                    -1,
                )),
            )
            .with_text("When you cast this spell, copy it for each other instant and sorcery spell you've cast this turn. You may choose new targets for the copies."),
        )
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                plus_one_counter(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Vigilance),
            ]),
        )
}
