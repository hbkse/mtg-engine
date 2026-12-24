use crate::ids::AKKI_ROCKSPEAKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Akki Rockspeaker: When this creature enters, add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKKI_ROCKSPEAKER,
        "Akki Rockspeaker",
        "{1}{R}",
        &["Goblin", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::add_mana(ManaType::Red),
        )
        .with_text("When this creature enters, add {R}."),
    )
}
