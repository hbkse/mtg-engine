use crate::ids::IGNITE_THE_FUTURE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ignite the Future: Exile the top three cards of your library. Until the end of your next turn, you may play those cards. If this spell was cast from a graveyard, you may play cards this way without paying their mana costs.
// Flashback {7}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    let may_play = |free: bool| Effect::MayPlay {
        what: Objects::named("exiled"),
        choose: None,
        until: PlayUntil::EndOfYourNextTurn,
        free,
        cast_only: false,
        terms: Default::default(),
    };
    CardDefinition::sorcery(IGNITE_THE_FUTURE, "Ignite the Future", "{3}{R}")
        .with_ability(Ability::flashback("{7}{R}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(3)),
                })
                .named("exiled"),
                may_play(false),
                // "You may": the mana cost can still be paid, or an
                // alternative one (rule 118.9 and the ruling).
                Effect::when(Condition::CastFromGraveyard, may_play(true)),
            ]),
        )
}
