use crate::ids::ATZOCAN_ARCHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Atzocan Archer: Reach
// When this creature enters, you may have it fight another target creature. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATZOCAN_ARCHER,
        "Atzocan Archer",
        "{2}{G}",
        &["Human", "Archer"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            // "You may [effect] target X": a required target plus Optional.
            Effect::Optional {
                effect: Box::new(Effect::Fight {
                    a: Objects::This,
                    b: Objects::Target(0),
                }),
            },
        )
        .with_text("When this creature enters, you may have it fight another target creature."),
    )
}
