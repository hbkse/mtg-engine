use crate::ids::DESTRUCTOR_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Destructor Dragon: Flying
// When this creature dies, destroy target noncreature permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DESTRUCTOR_DRAGON,
        "Destructor Dragon",
        "{4}{G}{G}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().not_type(CardType::Creature),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature dies, destroy target noncreature permanent."),
    )
}
