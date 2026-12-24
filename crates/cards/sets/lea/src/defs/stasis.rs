use crate::helpers::*;
use crate::ids::STASIS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Stasis: Players skip their untap steps.
// At the beginning of your upkeep, sacrifice this enchantment unless you pay {U}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STASIS, "Stasis", "{1}{U}")
        // Rule 614.10.
        .with_ability(Ability::Static(StaticAbility::SkipStep {
            who: Who::Any,
            step: Step::Untap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                // Rule 118.12.
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{U}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                        ObjectFilter::attached_self(),
                    )))),
                },
            )
            .with_text(
                "At the beginning of your upkeep, sacrifice this enchantment unless you pay {U}.",
            ),
        )
}
