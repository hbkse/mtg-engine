use crate::ids::CHANCELLOR_GORKON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Chancellor Gorkon: Vigilance
// When Chancellor Gorkon dies, exile up to two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHANCELLOR_GORKON,
        "Chancellor Gorkon",
        "{3}{W}{B}",
        &["Klingon", "Noble"],
        5,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::exile(Objects::EachTarget),
        )
        .with_text("When Chancellor Gorkon dies, exile up to two target creatures."),
    )
}
