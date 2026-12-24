use crate::helpers::*;
use crate::ids::AMBER_GRISTLE_OMAUL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Amber Gristle O'Maul: Haste
// Whenever Amber Gristle O'Maul attacks, you may discard your hand. If you do, draw a card for each player being attacked.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(AMBER_GRISTLE_OMAUL, "Amber Gristle O'Maul", "{3}{R}", &["Dwarf", "Cleric"], 3, 3)
    .legendary()
    .with_keywords(&[Keyword::Haste, Keyword::ChooseABackground])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            // Even an empty hand may be discarded (ruling).
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::CountPlayers {
                            players: PlayerRef::EachPlayer,
                            condition: Box::new(one_exists(
                                ObjectFilter::creature()
                                    .attacking_player(ControllerFilter::ThatPlayer),
                            )),
                        },
                    },
                ])),
            },
        )
        .with_text("Whenever Amber Gristle O'Maul attacks, you may discard your hand. If you do, draw a card for each player being attacked."),
    )
}
