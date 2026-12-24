use crate::ids::KROSAN_DRUID;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Krosan Druid: Kicker {4}{G} (You may pay an additional {4}{G} as you cast this spell.)
// When this creature enters, if it was kicked, you gain 10 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KROSAN_DRUID,
        "Krosan Druid",
        "{2}{G}",
        &["Centaur", "Druid"],
        2,
        3,
    )
    .with_ability(Ability::kicker("{4}{G}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            Effect::gain_life(10),
        )
        .with_text("When this creature enters, if it was kicked, you gain 10 life."),
    )
}
