use crate::ids::GOBLIN_RUINBLASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Ruinblaster: Kicker {R} (You may pay an additional {R} as you cast this spell.)
// Haste
// When this creature enters, if it was kicked, destroy target nonbasic land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_RUINBLASTER,
        "Goblin Ruinblaster",
        "{2}{R}",
        &["Goblin", "Shaman"],
        2,
        1,
    )
    .with_ability(Ability::kicker("{R}"))
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, if it was kicked, destroy target nonbasic land."),
    )
}
