use crate::ids::BENALISH_EMISSARY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Benalish Emissary: Kicker {1}{G}
// When this creature enters, if it was kicked, destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BENALISH_EMISSARY,
        "Benalish Emissary",
        "{2}{W}",
        &["Human", "Wizard"],
        1,
        4,
    )
    .with_ability(Ability::kicker("{1}{G}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, if it was kicked, destroy target land."),
    )
}
