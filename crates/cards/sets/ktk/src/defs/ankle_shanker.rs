use crate::helpers::*;
use crate::ids::ANKLE_SHANKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Ankle Shanker: Haste
// Whenever this creature attacks, creatures you control gain first strike and deathtouch until end of turn.
pub fn card() -> CardDefinition {
    let mine = || Objects::Matching(creatures_you_control());
    CardDefinition::creature(
        ANKLE_SHANKER,
        "Ankle Shanker",
        "{2}{R}{W}{B}",
        &["Goblin", "Berserker"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::gain_keyword(mine(), Keyword::FirstStrike),
            Effect::gain_keyword(mine(), Keyword::Deathtouch),
        ]))
        .with_text("Whenever this creature attacks, creatures you control gain first strike and deathtouch until end of turn."),
    )
}
