use crate::helpers::*;
use crate::ids::ARC_REACTOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;

// Arc Reactor: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// This artifact enters tapped.
// {T}: Add {C}{C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ARC_REACTOR, "Arc Reactor", "{5}")
        .with_ability(Ability::improvise())
        .with_ability(Ability::enters_tapped())
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![Colorless, Colorless, Colorless])),
        ))
}
