use crate::helpers::*;
use crate::ids::SANDWURM_CONVERGENCE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{Restriction, StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Sandwurm Convergence: Creatures with flying can't attack you or planeswalkers you control.
// At the beginning of your end step, create a 5/5 green Wurm creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SANDWURM_CONVERGENCE, "Sandwurm Convergence", "{6}{G}{G}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().with_keyword(Keyword::Flying),
            restriction: Restriction::cant_attack_player_or_planeswalkers(Who::You),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::You),
                vec![],
                Effect::create_tokens(token("akh", token_ids::WURM_5_5_GREEN), 1),
            )
            .with_text(
                "At the beginning of your end step, create a 5/5 green Wurm creature token.",
            ),
        )
}
