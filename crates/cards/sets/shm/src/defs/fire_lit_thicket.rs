use crate::helpers::*;
use crate::ids::FIRE_LIT_THICKET;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Fire-Lit Thicket: {T}: Add {C}.
// {R/G}, {T}: Add {R}{R}, {R}{G}, or {G}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(FIRE_LIT_THICKET, "Fire-Lit Thicket")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{R/G}"), Cost::Tap],
            Effect::produce(ManaProduce::AnyCombination {
                count: Amount::Fixed(2),
                options: vec![ManaType::Red, ManaType::Green],
                colors_of: None,
            }),
        ))
}
