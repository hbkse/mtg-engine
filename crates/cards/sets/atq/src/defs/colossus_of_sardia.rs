use crate::helpers::*;
use crate::ids::COLOSSUS_OF_SARDIA;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Colossus of Sardia: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
// This creature doesn't untap during your untap step.
// {9}: Untap this creature. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLOSSUS_OF_SARDIA,
        "Colossus of Sardia",
        "{9}",
        &["Golem"],
        9,
        9,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Trample])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        activated(
            vec![mana("{9}")],
            vec![],
            Effect::Untap(Objects::This),
            false,
            false,
            Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
            ])),
        )
        .with_text("{9}: Untap this creature. Activate only during your upkeep."),
    )
}
