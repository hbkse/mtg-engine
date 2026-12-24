use crate::helpers::*;
use crate::ids::GROVE_OF_THE_BURNWILLOWS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Grove of the Burnwillows: {T}: Add {C}.
// {T}: Add {R} or {G}. Each opponent gains 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::land(GROVE_OF_THE_BURNWILLOWS, "Grove of the Burnwillows")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::seq(vec![
                Effect::produce(ManaProduce::Choice {
                    options: vec![ManaType::Red, ManaType::Green],
                    count: 1,
                }),
                Effect::GainLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::Fixed(1),
                },
            ]),
        ))
}
