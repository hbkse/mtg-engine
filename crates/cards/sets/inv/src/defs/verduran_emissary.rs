use crate::ids::VERDURAN_EMISSARY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Verduran Emissary: Kicker {1}{R}
// When this creature enters, if it was kicked, destroy target artifact. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VERDURAN_EMISSARY, "Verduran Emissary", "{2}{G}", &["Human", "Wizard"], 2, 3)
    .with_ability(Ability::kicker("{1}{R}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        )
        .with_text("When this creature enters, if it was kicked, destroy target artifact. It can't be regenerated."),
    )
}
