use crate::helpers::*;
use crate::ids::NIM_ABOMINATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Nim Abomination: At the beginning of your end step, if this creature is untapped, you lose 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIM_ABOMINATION,
        "Nim Abomination",
        "{2}{B}",
        &["Zombie"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            this_is_untapped(),
            vec![],
            lose(3, PlayerRef::Controller),
        )
        .with_text(
            "At the beginning of your end step, if this creature is untapped, you lose 3 life.",
        ),
    )
}
