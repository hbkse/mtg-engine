use crate::ids::ANGEL_OF_SALVATION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo};
use mtg_engine_core::target::TargetSpec;

// Angel of Salvation: Flash; convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Flying
// When this creature enters, prevent the next 5 damage that would be dealt this turn to any number of targets, divided as you choose.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGEL_OF_SALVATION,
        "Angel of Salvation",
        "{6}{W}{W}",
        &["Angel"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Convoke, Keyword::Flying])
    .with_ability(
        // Rules 601.2d / 615.7: a shield for each target with its share.
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target().divided_among_at_most(5, 5)],
            DamageShield::to(DamageTo::EachTarget)
                .next(Amount::Listings)
                .effect(),
        )
        .with_text("When this creature enters, prevent the next 5 damage that would be dealt this turn to any number of targets, divided as you choose."),
    )
}
