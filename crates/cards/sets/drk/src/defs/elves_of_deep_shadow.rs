use crate::helpers::*;
use crate::ids::ELVES_OF_DEEP_SHADOW;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Elves of Deep Shadow: {T}: Add {B}. This creature deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVES_OF_DEEP_SHADOW,
        "Elves of Deep Shadow",
        "{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::seq(vec![
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Black])),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Fixed(1),
            },
        ]),
    ))
}
