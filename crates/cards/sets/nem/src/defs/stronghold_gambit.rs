use crate::ids::STRONGHOLD_GAMBIT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Stronghold Gambit: Each player chooses a card in their hand. Then each player reveals their chosen card. The owner of each creature card revealed this way with the lowest mana value puts it onto the battlefield.
pub fn card() -> CardDefinition {
    let revealed_creatures = || {
        ObjectFilter::card_in_hand()
            .with_type(CardType::Creature)
            .among(Objects::named("revealed"))
    };
    CardDefinition::sorcery(STRONGHOLD_GAMBIT, "Stronghold Gambit", "{1}{R}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 101.4a: hidden until every player has chosen.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
                    count: Amount::Fixed(1),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }),
            }
            .named("chosen"),
            Effect::Reveal(Objects::named("chosen")).named("revealed"),
            // Tied for the lowest, each of them.
            Effect::PutOntoBattlefield {
                what: Objects::Matching(revealed_creatures().max_mana_value_amount(
                    Amount::Aggregate {
                        over: Objects::Matching(revealed_creatures()),
                        what: Aggregate::LeastManaValue,
                    },
                )),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ]),
    )
}
