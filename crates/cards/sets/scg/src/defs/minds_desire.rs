use crate::helpers::*;
use crate::ids::MINDS_DESIRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mind's Desire: Shuffle your library. Then exile the top card of your library. Until end of turn, you may play that card without paying its mana cost.
// Storm (When you cast this spell, copy it for each spell cast before it this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MINDS_DESIRE, "Mind's Desire", "{4}{U}{U}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: true,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
        .with_ability(Ability::storm())
}
