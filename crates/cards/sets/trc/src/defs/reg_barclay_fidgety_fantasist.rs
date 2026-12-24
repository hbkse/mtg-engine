use crate::helpers::*;
use crate::ids::REG_BARCLAY_FIDGETY_FANTASIST;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Reg Barclay, Fidgety Fantasist: Seek out — Whenever you draw your second card each turn, create a token that's a copy of another target creature you control, except it isn't legendary, it's an Illusion artifact in addition to its other types, and it has haste. Exile that token at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REG_BARCLAY_FIDGETY_FANTASIST,
        "Reg Barclay, Fidgety Fantasist",
        "{2}{U}{R}",
        &["Human", "Artificer"],
        1,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![TargetSpec::creature().you_control().other()],
            Effect::seq(vec![
                token_copy(
                    Objects::Target(0),
                    CopyExceptions {
                        not_legendary: true,
                        add_types: vec![CardType::Artifact],
                        add_subtypes: vec!["Illusion".into()],
                        add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                        ..Default::default()
                    },
                )
                .named("created"),
                // Rule 603.7c: the token, fixed now.
                at_next_end_step(Effect::exile(Objects::named("created"))),
            ]),
        )
        .with_text("Seek out — Whenever you draw your second card each turn, create a token that's a copy of another target creature you control, except it isn't legendary, it's an Illusion artifact in addition to its other types, and it has haste. Exile that token at the beginning of the next end step."),
    )
}
