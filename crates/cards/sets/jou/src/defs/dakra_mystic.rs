use crate::helpers::*;
use crate::ids::DAKRA_MYSTIC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Dakra Mystic: {U}, {T}: Each player reveals the top card of their library. You may put the revealed cards into their owners' graveyards. If you don't, each player draws a card.
pub fn card() -> CardDefinition {
    let each_player = |effect: Effect| Effect::ForEachPlayer {
        players: PlayerRef::EachPlayer,
        effect: Box::new(effect),
    };
    CardDefinition::creature(
        DAKRA_MYSTIC,
        "Dakra Mystic",
        "{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                each_player(Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::ThatPlayer,
                    count: Box::new(Amount::Fixed(1)),
                })),
                // Decided after the cards are revealed (ruling): the
                // revealed cards are the tops. Putting them into graveyards
                // isn't milling (701.17a).
                Effect::ChoiceOf(vec![
                    Effect::PutIntoGraveyard(Objects::TopOfLibrary {
                        of: PlayerRef::EachPlayer,
                        count: Box::new(Amount::Fixed(1)),
                    }).worded("Put the revealed cards into their owners' graveyards"),
                    each_player(Effect::DrawCards {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::Fixed(1),
                    }).worded("Each player draws a card"),
                ]),
            ]),
        )
        .with_text("{U}, {T}: Each player reveals the top card of their library. You may put the revealed cards into their owners' graveyards. If you don't, each player draws a card."),
    )
}
