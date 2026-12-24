use crate::helpers::*;
use crate::ids::REFEREE_SQUAD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Referee Squad: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Vigilance
// When this creature enters, tap target creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REFEREE_SQUAD,
        "Referee Squad",
        "{2}{U}",
        &["Homunculus"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Convoke, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            tap_and_stun(Objects::Target(0)),
        )
        .with_text("When this creature enters, tap target creature an opponent controls and put a stun counter on it."),
    )
}
