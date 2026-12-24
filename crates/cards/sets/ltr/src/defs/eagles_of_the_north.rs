use crate::helpers::*;
use crate::ids::EAGLES_OF_THE_NORTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Eagles of the North: Flying
// When this creature enters, creatures you control get +1/+0 and gain first strike until end of turn.
// Plainscycling {1} ({1}, Discard this card: Search your library for a Plains card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(EAGLES_OF_THE_NORTH, "Eagles of the North", "{5}{W}", &["Bird", "Soldier"], 3, 3)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            pump_team(1, 0),
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::FirstStrike,
            ),
        ]))
        .with_text("When this creature enters, creatures you control get +1/+0 and gain first strike until end of turn."),
    )
    .with_ability(Ability::typecycling("Plains", "{1}"))
}
