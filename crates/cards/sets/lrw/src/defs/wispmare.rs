use crate::ids::WISPMARE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wispmare: Flying
// When this creature enters, destroy target enchantment.
// Evoke {W} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WISPMARE, "Wispmare", "{2}{W}", &["Elemental"], 1, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this creature enters, destroy target enchantment."),
        )
        .evoke("{W}")
}
