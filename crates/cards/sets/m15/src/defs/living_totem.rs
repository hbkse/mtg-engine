use crate::helpers::*;
use crate::ids::LIVING_TOTEM;
use mtg_engine_core::ability::{Ability, Keyword::Convoke, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Living Totem: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// When this creature enters, you may put a +1/+1 counter on another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIVING_TOTEM,
        "Living Totem",
        "{3}{G}",
        &["Plant", "Elemental"],
        2,
        3,
    )
    .with_keywords(&[Convoke])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().other()],
            Effect::Optional {
                effect: Box::new(plus_one_counter(Objects::Target(0))),
            },
        )
        .with_text(
            "When this creature enters, you may put a +1/+1 counter on another target creature.",
        ),
    )
}
