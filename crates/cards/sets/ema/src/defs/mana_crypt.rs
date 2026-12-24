use crate::helpers::*;
use crate::ids::MANA_CRYPT;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Mana Crypt: At the beginning of your upkeep, flip a coin. If you lose the flip, this artifact deals 3 damage to you.
// {T}: Add {C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MANA_CRYPT, "Mana Crypt", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::flip_coin(
                    None,
                    Some(Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::Controller),
                        amount: Amount::Fixed(3),
                    }),
                ),
            )
            .with_text("At the beginning of your upkeep, flip a coin. If you lose the flip, this artifact deals 3 damage to you."),
        )
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless; 2])),
        ))
}
