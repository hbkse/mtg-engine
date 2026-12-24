use crate::ids::GIANT_AMBUSH_BEETLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;

// Giant Ambush Beetle: Haste
// When this creature enters, you may have target creature block it this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIANT_AMBUSH_BEETLE,
        "Giant Ambush Beetle",
        "{3}{B/G}{R}",
        &["Insect"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::must_block(Objects::Target(0), Objects::This)),
            },
        )
        .with_text(
            "When this creature enters, you may have target creature block it this turn if able.",
        ),
    )
}
