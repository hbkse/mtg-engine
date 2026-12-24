use crate::helpers::*;
use crate::ids::TOLARIAN_ACADEMY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Tolarian Academy: {T}: Add {U} for each artifact you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(TOLARIAN_ACADEMY, "Tolarian Academy")
        .legendary()
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Per {
                mana: ManaType::Blue,
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            }),
        ))
}
