use crate::helpers::*;
use crate::ids::COGWORK_ASSEMBLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Cogwork Assembler: {7}: Create a token that's a copy of target artifact. That token gains haste. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COGWORK_ASSEMBLER, "Cogwork Assembler", "{3}", &["Assembly-Worker"], 2, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{7}")],
                vec![TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))],
                Effect::seq(vec![
                    token_copy(Objects::Target(0), CopyExceptions::default()).named("created"),
                    // "That token gains haste": an effect on it with no
                    // duration (it isn't part of its copiable values).
                    Effect::Continuous {
                        what: Objects::named("created"),
                        kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(Keyword::Haste))),
                        until_end_of_turn: false,
                    },
                    // Rule 603.7c: the token, fixed when the delayed trigger
                    // is created.
                    at_next_end_step(Effect::exile(Objects::named("created"))),
                ]),
            )
            .with_text("{7}: Create a token that's a copy of target artifact. That token gains haste. Exile it at the beginning of the next end step."),
        )
}
