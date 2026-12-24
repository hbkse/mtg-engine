use crate::ids::MOB_LOOKOUT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mob Lookout: When this creature enters, target creature you control connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOB_LOOKOUT,
        "Mob Lookout",
        "{1}{U/B}",
        &["Human", "Rogue", "Villain"],
        0,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control()],
            Effect::connive_objects(Objects::Target(0)),
        )
        .with_text("When this creature enters, target creature you control connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)"),
    )
}
