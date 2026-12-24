use crate::helpers::*;
use crate::ids::AERIAL_CARAVAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};

// Aerial Caravan: Flying
// {1}{U}{U}: Exile the top card of your library. Until end of turn, you may play that card. (Reveal the card as you exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(AERIAL_CARAVAN, "Aerial Caravan", "{4}{U}{U}", &["Human", "Soldier"], 4, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::activated(
            vec![mana("{1}{U}{U}")],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("{1}{U}{U}: Exile the top card of your library. Until end of turn, you may play that card. (Reveal the card as you exile it.)"))
}
