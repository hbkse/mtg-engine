use crate::ids::NOXIOUS_VAPORS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Noxious Vapors: Each player reveals their hand, chooses one card of each color from it, then discards all other nonland cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NOXIOUS_VAPORS, "Noxious Vapors", "{1}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Reveal(Objects::Matching(ObjectFilter::card_in_hand())),
            // Rules 101.4 / 105.2: each player in turn chooses one for each
            // color; a card of several colors may be chosen for any or all
            // of them.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::choose_one_of_each(
                    PlayerRef::ThatPlayer,
                    ObjectFilter::card_in_hand().controlled_by_that_player(),
                    Color::ALL
                        .into_iter()
                        .map(|c| ObjectFilter::in_zone(FilterZone::Any).color(c))
                        .collect(),
                )),
            }
            .named("chosen"),
            Effect::DiscardObjects(Objects::Matching(
                ObjectFilter::card_in_hand()
                    .not_type(CardType::Land)
                    .other_than(Objects::named("chosen")),
            )),
        ]),
    )
}
