use crate::helpers::*;
use crate::ids::TARNISHED_CITADEL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Tarnished Citadel: {T}: Add {C}.
// {T}: Add one mana of any color. This land deals 3 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(TARNISHED_CITADEL, "Tarnished Citadel")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::seq(vec![
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                }),
                Effect::damage(3, DamageTo::Players(PlayerRef::Controller)),
            ]),
        ))
}
