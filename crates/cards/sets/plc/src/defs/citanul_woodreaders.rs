use crate::ids::CITANUL_WOODREADERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Citanul Woodreaders: Kicker {2}{G} (You may pay an additional {2}{G} as you cast this spell.)
// When this creature enters, if it was kicked, draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CITANUL_WOODREADERS,
        "Citanul Woodreaders",
        "{2}{G}",
        &["Human", "Druid"],
        1,
        4,
    )
    .with_ability(Ability::kicker("{2}{G}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            Effect::draw(2),
        )
        .with_text("When this creature enters, if it was kicked, draw two cards."),
    )
}
