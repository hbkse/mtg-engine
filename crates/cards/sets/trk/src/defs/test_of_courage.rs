use crate::ids::TEST_OF_COURAGE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Test of Courage: Choose one —
// • Alter the Past — Exile target card from a graveyard. You gain 2 life.
// • Obliterate the Transwarp Network — Destroy target artifact or enchantment with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEST_OF_COURAGE, "Test of Courage", "{G}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::gain_life(2),
            ]),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Artifact, CardType::Enchantment])
                    .max_mana_value(3),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
