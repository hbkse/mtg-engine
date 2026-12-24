use crate::helpers::*;
use crate::ids::COMMANDER_RAFFI_MUSIKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Commander Raffi Musiker: When Commander Musiker enters, choose one —
// • Exile up to one target card from a graveyard. You gain 2 life.
// • Investigate. You lose 2 life. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COMMANDER_RAFFI_MUSIKER,
        "Commander Raffi Musiker",
        "{2}{B}",
        &["Human", "Officer"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
                    Effect::seq(vec![
                        Effect::exile(Objects::Target(0)),
                        Effect::gain_life(2),
                    ]),
                ),
                (
                    vec![],
                    Effect::seq(vec![Effect::investigate(), lose(2, PlayerRef::Controller)]),
                ),
            ],
            false,
        )
        .with_text("When Commander Musiker enters, choose one —\n• Exile up to one target card from a graveyard. You gain 2 life.\n• Investigate. You lose 2 life. (Create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")"),
    )
}
