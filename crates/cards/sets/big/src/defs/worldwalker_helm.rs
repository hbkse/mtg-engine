use crate::helpers::*;
use crate::ids::WORLDWALKER_HELM;
use crate::token_ids;
use mtg_engine_core::ability::{
    Ability, CopyExceptions, Cost, Instead, ProposedEvent, StaticAbility, Who,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Worldwalker Helm: If you would create one or more artifact tokens, instead create those tokens plus an additional Map token. (It's an artifact with "{1}, {T}, Sacrifice this token: Target creature you control explores. Activate only as a sorcery.")
// {1}{U}, {T}: Create a token that's a copy of target artifact token you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WORLDWALKER_HELM, "Worldwalker Helm", "{2}{U}")
        // Rules 614.1a, 111.1.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::TokensCreated {
                by: Who::Any,
                what: Some(
                    ObjectFilter::permanent()
                        .you_own()
                        .with_type(CardType::Artifact),
                ),
            },
            instead: Instead::AlsoCreateToken(Box::new(token("big", token_ids::MAP))),
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .token(true)
                        .you_control(),
                )],
                token_copy(Objects::Target(0), CopyExceptions::default()),
            )
            .with_text(
                "{1}{U}, {T}: Create a token that's a copy of target artifact token you control.",
            ),
        )
}
