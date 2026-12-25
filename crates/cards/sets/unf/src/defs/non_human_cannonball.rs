use crate::helpers::*;
use crate::ids::NON_HUMAN_CANNONBALL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};

// Non-Human Cannonball: When this creature dies, roll a six-sided die. If the result is 4 or less, this creature deals that much damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NON_HUMAN_CANNONBALL, "Non-Human Cannonball", "{2}{R}", &["Clown", "Robot"], 4, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::seq(vec![
                    Effect::roll_die(6, vec![]).named("result"),
                    Effect::when(
                        Condition::Not(Box::new(Condition::AmountAtLeast {
                            amount: Amount::named("result"),
                            n: 5,
                        })),
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::Controller),
                            amount: Amount::named("result"),
                        },
                    ),
                ]),
            )
            .with_text("When this creature dies, roll a six-sided die. If the result is 4 or less, this creature deals that much damage to you."),
        )
}
