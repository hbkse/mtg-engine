use crate::helpers::*;
use crate::ids::DEADEYE_TORMENTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deadeye Tormentor: Raid — When this creature enters, if you attacked this turn, target opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEADEYE_TORMENTOR,
        "Deadeye Tormentor",
        "{2}{B}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::you_attacked_this_turn(),
            vec![TargetSpec::opponent()],
            discard_for(1, PlayerRef::Target(0)),
        )
        .with_text("Raid — When this creature enters, if you attacked this turn, target opponent discards a card."),
    )
}
