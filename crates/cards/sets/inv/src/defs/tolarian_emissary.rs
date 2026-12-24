use crate::ids::TOLARIAN_EMISSARY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tolarian Emissary: Kicker {1}{W}
// Flying
// When this creature enters, if it was kicked, destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOLARIAN_EMISSARY,
        "Tolarian Emissary",
        "{2}{U}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(Ability::kicker("{1}{W}"))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, if it was kicked, destroy target enchantment."),
    )
}
