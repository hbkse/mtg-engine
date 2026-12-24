use crate::helpers::*;
use crate::ids::BLIGHT_PILE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Blight Pile: Defender
// {2}{B}, {T}: Each opponent loses X life, where X is the number of creatures with defender you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLIGHT_PILE, "Blight Pile", "{1}{B}", &["Phyrexian"], 3, 3)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}"), Cost::Tap],
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: count(creatures_you_control().with_keyword(Keyword::Defender)),
                },
            )
            .with_text("{2}{B}, {T}: Each opponent loses X life, where X is the number of creatures with defender you control."),
        )
}
