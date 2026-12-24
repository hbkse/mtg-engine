use crate::helpers::*;
use crate::ids::FIRE_SPRITES;
use mtg_engine_core::ability::{Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Fire Sprites: Flying
// {G}, {T}: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FIRE_SPRITES, "Fire Sprites", "{1}{G}", &["Faerie"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(mana_ability(
            vec![mana("{G}"), Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Red])),
        ))
}
