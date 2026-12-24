use crate::ids::TORCH_THE_WITNESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Torch the Witness: Torch the Witness deals twice X damage to target creature. If excess damage was dealt to that creature this way, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TORCH_THE_WITNESS, "Torch the Witness", "{X}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Scaled(Box::new(Amount::X), 2),
            }
            .named("damaged"),
            // Rule 120.4a: the excess damage.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::excess_named("damaged"),
                    n: 1,
                },
                Effect::investigate(),
            ),
        ]),
    )
}
