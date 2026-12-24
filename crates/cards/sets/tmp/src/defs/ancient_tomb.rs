use crate::helpers::*;
use crate::ids::ANCIENT_TOMB;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Ancient Tomb: {T}: Add {C}{C}. This land deals 2 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(ANCIENT_TOMB, "Ancient Tomb").with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::seq(vec![
            Effect::produce(ManaProduce::Fixed(vec![
                ManaType::Colorless,
                ManaType::Colorless,
            ])),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Fixed(2),
            },
        ]),
    ))
}
