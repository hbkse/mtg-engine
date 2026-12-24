use crate::helpers::*;
use crate::ids::GOLEM_FOUNDRY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Golem Foundry: Whenever you cast an artifact spell, you may put a charge counter on this artifact.
// Remove three charge counters from this artifact: Create a 3/3 colorless Golem artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GOLEM_FOUNDRY, "Golem Foundry", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Artifact)),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, named("charge"), 1)),
                },
            )
            .with_text("Whenever you cast an artifact spell, you may put a charge counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::RemoveCounters {
                    counter: named("charge"),
                    count: 3,
                }],
                vec![],
                Effect::create_tokens(
                    token("som", token_ids::GOLEM_3_3_COLORLESS_ARTIFACT),
                    1,
                ),
            )
            .with_text("Remove three charge counters from this artifact: Create a 3/3 colorless Golem artifact creature token."),
        )
}
