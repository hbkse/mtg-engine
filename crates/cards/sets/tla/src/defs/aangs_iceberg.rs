use crate::ids::AANGS_ICEBERG;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aang's Iceberg: Flash
// When this enchantment enters, exile up to one other target nonland permanent until this enchantment leaves the battlefield.
// Waterbend {3}: Sacrifice this enchantment. If you do, scry 2. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AANGS_ICEBERG, "Aang's Iceberg", "{2}{W}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![
                    TargetSpec::object(ObjectFilter::permanent().not_type(CardType::Land))
                        .other()
                        .optional(),
                ],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("When this enchantment enters, exile up to one other target nonland permanent until this enchantment leaves the battlefield."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::waterbend("{3}")],
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::when(Condition::YouSacrificedThisWay, Effect::scry(2)),
                ]),
            )
            .with_text("Waterbend {3}: Sacrifice this enchantment. If you do, scry 2."),
        )
}
