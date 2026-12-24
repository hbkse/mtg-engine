use crate::helpers::*;
use crate::ids::UNHOLY_HUNGER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Unholy Hunger: Destroy target creature.
// Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNHOLY_HUNGER, "Unholy Hunger", "{3}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Spell mastery (an ability word, rule 207.2c), checked as the
            // spell resolves.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: count(instant_or_sorcery_in_your_graveyard()),
                    n: 2,
                },
                Effect::gain_life(2),
            ),
        ]),
    )
}
