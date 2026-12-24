use crate::ids::DUSKMANTLE_SEER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Duskmantle Seer: Flying
// At the beginning of your upkeep, each player reveals the top card of their library, loses life equal to that card's mana value, then puts it into their hand.
pub fn card() -> CardDefinition {
    let top = |of| Objects::TopOfLibrary {
        of,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        DUSKMANTLE_SEER,
        "Duskmantle Seer",
        "{2}{U}{B}",
        &["Vampire", "Wizard"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top(PlayerRef::EachPlayer)),
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::LoseLife {
                        player: PlayerRef::ThatPlayer,
                        amount: Amount::Quantity {
                            of: top(PlayerRef::ThatPlayer),
                            what: Quantity::ManaValue,
                        },
                    }),
                },
                Effect::ReturnToHand(top(PlayerRef::EachPlayer)),
            ]),
        )
        .with_text("At the beginning of your upkeep, each player reveals the top card of their library, loses life equal to that card's mana value, then puts it into their hand."),
    )
}
