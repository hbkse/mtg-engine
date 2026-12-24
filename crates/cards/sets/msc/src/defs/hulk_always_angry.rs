use crate::ids::HULK_ALWAYS_ANGRY;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hulk, Always Angry: Trample
// When Hulk enters, destroy all artifacts.
// Hulk attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HULK_ALWAYS_ANGRY,
        "Hulk, Always Angry",
        "{5}{R}{R}",
        &["Gamma", "Berserker", "Hero"],
        9,
        9,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )))
        .with_text("When Hulk enters, destroy all artifacts."),
    )
    // Rule 508.1d: a requirement.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
