use crate::ids::VARIABLE_CHASER_ARC_OF_FORTUNE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Variable Chaser: Flying, prowess. This creature enters prepared.
// // Arc of Fortune: Each player may discard their hand and draw seven cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VARIABLE_CHASER_ARC_OF_FORTUNE,
        "Variable Chaser",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::prowess())
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::sorcery(VARIABLE_CHASER_ARC_OF_FORTUNE, "Arc of Fortune", "{2}{U}").spell(
            vec![],
            Effect::EachPlayerMay {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::EachWhoDoes,
                        count: None,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::EachWhoDoes,
                        count: Amount::Fixed(7),
                    },
                ])),
            },
        ),
    )
}
