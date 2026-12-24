use crate::ids::KOR_AERONAUT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Kor Aeronaut: Kicker {1}{W} (You may pay an additional {1}{W} as you cast this spell.)
// Flying
// When this creature enters, if it was kicked, target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOR_AERONAUT,
        "Kor Aeronaut",
        "{W}{W}",
        &["Kor", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::kicker("{1}{W}"))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("When this creature enters, if it was kicked, target creature gains flying until end of turn."),
    )
}
