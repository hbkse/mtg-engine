use crate::ids::ATRAXI_WARDEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Atraxi Warden: Flying
// When this creature enters, exile up to one target tapped creature.
// Suspend 5—{1}{W} (Rather than cast this card from your hand, you may pay {1}{W} and exile it with five time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATRAXI_WARDEN,
        "Atraxi Warden",
        "{4}{W}{W}",
        &["Alien", "Eye"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true)).optional()],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("When this creature enters, exile up to one target tapped creature."),
    )
    .suspend(5, "{1}{W}")
}
