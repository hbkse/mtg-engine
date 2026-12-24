use crate::helpers::*;
use crate::ids::ARCBOUND_CRUSHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Objects;

// Arcbound Crusher: Trample
// Whenever another artifact enters, put a +1/+1 counter on this creature.
// Modular 1 (This creature enters with a +1/+1 counter on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCBOUND_CRUSHER,
        "Arcbound Crusher",
        "{4}",
        &["Juggernaut"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Trample])
    .modular(1)
    .with_ability(
        Ability::triggered(
            Trigger::enters(artifact().other()),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever another artifact enters, put a +1/+1 counter on this creature."),
    )
}
