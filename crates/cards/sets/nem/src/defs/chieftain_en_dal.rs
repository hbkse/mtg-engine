use crate::ids::CHIEFTAIN_EN_DAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Chieftain en-Dal: Whenever this creature attacks, attacking creatures gain first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHIEFTAIN_EN_DAL,
        "Chieftain en-Dal",
        "{1}{W}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::gain_keyword(
                Objects::Matching(ObjectFilter::creature().attacking()),
                Keyword::FirstStrike,
            ),
        )
        .with_text("Whenever this creature attacks, attacking creatures gain first strike until end of turn."),
    )
}
