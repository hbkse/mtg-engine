use crate::helpers::*;
use crate::ids::THE_FANTASTICAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// The Fantasticar: Flying
// Whenever you cast a noncreature spell, you may have The Fantasticar become an artifact creature until end of turn.
// Whenever you cast your fourth noncreature spell each turn, you may sacrifice The Fantasticar. If you do, create four 4/4 colorless Construct artifact creature tokens with flying and haste.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_FANTASTICAR, "The Fantasticar", "{3}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(noncreature_spell()),
                vec![],
                Effect::Optional {
                    effect: Box::new(becomes_artifact_creature(Objects::This, true)),
                },
            )
            .with_text("Whenever you cast a noncreature spell, you may have The Fantasticar become an artifact creature until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts_nth(Who::You, noncreature_spell(), 4),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::attached_self(),
                    },
                    then: Some(Box::new(Effect::create_tokens(
                        token("msc", token_ids::CONSTRUCT_4_4_COLORLESS_ARTIFACT_FLYING_HASTE),
                        4,
                    ))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you cast your fourth noncreature spell each turn, you may sacrifice The Fantasticar. If you do, create four 4/4 colorless Construct artifact creature tokens with flying and haste."),
        )
}
