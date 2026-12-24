use crate::ids::VULTURE_SCHEMING_SCAVENGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Vulture, Scheming Scavenger: Flying
// Whenever Vulture attacks, other Villains you control gain flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VULTURE_SCHEMING_SCAVENGER,
        "Vulture, Scheming Scavenger",
        "{5}{U/B}",
        &["Human", "Artificer", "Villain"],
        4,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::gain_keyword(
                Objects::Matching(
                    ObjectFilter::permanent()
                        .subtype("Villain")
                        .you_control()
                        .other(),
                ),
                Keyword::Flying,
            ),
        )
        .with_text(
            "Whenever Vulture attacks, other Villains you control gain flying until end of turn.",
        ),
    )
}
