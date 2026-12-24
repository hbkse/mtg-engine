use crate::ids::ORAN_RIEF_RECLUSE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Oran-Rief Recluse: Kicker {2}{G} (You may pay an additional {2}{G} as you cast this spell.)
// Reach (This creature can block creatures with flying.)
// When this creature enters, if it was kicked, destroy target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORAN_RIEF_RECLUSE,
        "Oran-Rief Recluse",
        "{2}{G}",
        &["Spider"],
        1,
        3,
    )
    .with_ability(Ability::kicker("{2}{G}"))
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, if it was kicked, destroy target creature with flying.",
        ),
    )
}
