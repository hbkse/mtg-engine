use crate::helpers::*;
use crate::ids::RAVENOUS_VAMPIRE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Ravenous Vampire: Flying
// At the beginning of your upkeep, you may sacrifice a nonartifact creature. If you do, put a +1/+1 counter on this creature. If you don't, tap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVENOUS_VAMPIRE,
        "Ravenous Vampire",
        "{3}{B}{B}",
        &["Vampire"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::creature()
                        .not_type(CardType::Artifact)
                        .you_control(),
                },
                then: Some(Box::new(plus_one_counter(Objects::This))),
                otherwise: Some(Box::new(Effect::Tap(Objects::This))),
            },
        )
        .with_text("At the beginning of your upkeep, you may sacrifice a nonartifact creature. If you do, put a +1/+1 counter on this creature. If you don't, tap this creature."),
    )
}
