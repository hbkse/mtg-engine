use crate::ids::IRE_SHAMAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ire Shaman: Menace (This creature can't be blocked except by two or more creatures.)
// Megamorph {R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
// When this creature is turned face up, exile the top card of your library. Until end of turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IRE_SHAMAN, "Ire Shaman", "{1}{R}", &["Orc", "Shaman"], 2, 1)
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::megamorph("{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(Amount::Fixed(1)) }).named("exiled"),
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
        .with_text("When this creature is turned face up, exile the top card of your library. Until end of turn, you may play that card."),
    )
}
