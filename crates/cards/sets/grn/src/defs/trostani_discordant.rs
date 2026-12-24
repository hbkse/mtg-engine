use crate::helpers::*;
use crate::ids::TROSTANI_DISCORDANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Trostani Discordant: Other creatures you control get +1/+1.
// When Trostani enters, create two 1/1 white Soldier creature tokens with lifelink.
// At the beginning of your end step, each player gains control of all creatures they own.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TROSTANI_DISCORDANT,
        "Trostani Discordant",
        "{3}{G}{W}",
        &["Dryad"],
        1,
        4,
    )
    .legendary()
    .with_ability(Ability::anthem(creatures_you_control().other(), 1, 1))
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("grn", token_ids::SOLDIER_1_1_WHITE_LIFELINK),
            2,
        ))
        .with_text("When Trostani enters, create two 1/1 white Soldier creature tokens with lifelink."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::GainControl {
                    what: Objects::Matching(
                        ObjectFilter::creature().owned_by(ControllerFilter::ThatPlayer),
                    ),
                    player: PlayerRef::ThatPlayer,
                    until_end_of_turn: false,
                }),
            },
        )
        .with_text("At the beginning of your end step, each player gains control of all creatures they own."),
    )
}
