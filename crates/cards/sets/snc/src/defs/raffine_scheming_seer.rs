use crate::helpers::*;
use crate::ids::RAFFINE_SCHEMING_SEER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Raffine, Scheming Seer: Flying, ward {1}
// Whenever you attack, target attacking creature connives X, where X is the number of attacking creatures. (Draw X cards, then discard X cards. Put a +1/+1 counter on that creature for each nonland card discarded this way.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAFFINE_SCHEMING_SEER,
        "Raffine, Scheming Seer",
        "{W}{U}{B}",
        &["Sphinx", "Demon"],
        1,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ward("{1}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::connive_objects_n(
                Objects::Target(0),
                count(ObjectFilter::creature().attacking()),
            ),
        )
        .with_text("Whenever you attack, target attacking creature connives X, where X is the number of attacking creatures."),
    )
}
