use crate::helpers::*;
use crate::ids::NEHEB_DREADHORDE_CHAMPION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Neheb, Dreadhorde Champion: Trample
// Whenever Neheb deals combat damage to a player or planeswalker, you may discard any number of cards. If you do, draw that many cards and add that much {R}. Until end of turn, you don't lose this mana as steps and phases end.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NEHEB_DREADHORDE_CHAMPION, "Neheb, Dreadhorde Champion", "{2}{R}{R}", &["Zombie", "Minotaur", "Warrior"], 5, 4).legendary()
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                combat_damage_to_player_or_planeswalker(ObjectFilter::attached_self()),
                vec![],
                Effect::seq(vec![
                    Effect::DiscardAnyNumber {
                        player: PlayerRef::Controller,
                        max: None,
                    }.named("discarded"),
                    Effect::ProduceMana {
                        mana: ManaProduce::ChoiceCounted {
                            options: vec![ManaType::Red],
                            count: Amount::named("discarded"),
                        },
                        restriction: None,
                        rider: None,
                        persistent: true,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::named("discarded"),
                    },
                ]),
            )
            .with_text("Whenever Neheb deals combat damage to a player or planeswalker, you may discard any number of cards. If you do, draw that many cards and add that much {R}. Until end of turn, you don't lose this mana as steps and phases end."),
        )
}
