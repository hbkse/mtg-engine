use crate::helpers::*;
use crate::ids::AVENGING_HUNTBONDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Avenging Huntbonder: Double strike
// Whenever this creature attacks, put a double strike counter on another target attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AVENGING_HUNTBONDER, "Avenging Huntbonder", "{3}{W}{W}", &["Human", "Warrior"], 3, 3)
        .with_keywords(&[Keyword::DoubleStrike])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(ObjectFilter::creature().attacking().other())],
                // Rule 122.1b: a keyword counter.
                put_counters(Objects::Target(0), named("double strike"), 1),
            )
            .with_text("Whenever this creature attacks, put a double strike counter on another target attacking creature."),
        )
}
