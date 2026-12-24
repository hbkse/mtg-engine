use crate::ids::BRILLIANT_ULTIMATUM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, CardSource, Effect, Objects, PlayerRef};

// Brilliant Ultimatum: Exile the top five cards of your library. An opponent separates those cards into two piles. You may play lands and cast spells from one of those piles. If you cast a spell this way, you cast it without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        BRILLIANT_ULTIMATUM,
        "Brilliant Ultimatum",
        "{W}{W}{U}{U}{U}{B}{B}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(5)),
            })
            .named("exiled"),
            Effect::ChosenBy {
                chooser: PlayerRef::EachOpponent,
                effect: Box::new(Effect::separate_piles(
                    CardSource::Those(Objects::named("exiled")),
                    PlayerRef::Controller,
                    CardDestination::Stay,
                    CardDestination::Stay,
                )),
            }
            .named("pile"),
            Effect::cast_any_number(Objects::named("pile"), true).playing_lands(),
        ]),
    )
}
