use crate::helpers::*;
use crate::ids::GRAVEN_CAIRNS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Graven Cairns: {T}: Add {C}.
// {B/R}, {T}: Add {B}{B}, {B}{R}, or {R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(GRAVEN_CAIRNS, "Graven Cairns")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{B/R}"), Cost::Tap],
            Effect::produce(ManaProduce::AnyCombination {
                count: Amount::Fixed(2),
                options: vec![ManaType::Black, ManaType::Red],
                colors_of: None,
            }),
        ))
}
