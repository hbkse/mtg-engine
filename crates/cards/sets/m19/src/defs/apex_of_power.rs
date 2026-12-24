use crate::helpers::*;
use crate::ids::APEX_OF_POWER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, Effect, ManaProduce, Objects, PlayUntil, PlayerRef,
};

// Apex of Power: Exile the top seven cards of your library. Until end of turn, you may cast spells from among them.
// If this spell was cast from your hand, add ten mana of any one color.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(APEX_OF_POWER, "Apex of Power", "{7}{R}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(7)),
            })
            .named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: true,
                terms: Default::default(),
            },
            Effect::when(
                Condition::CastFromHand,
                Effect::produce(ManaProduce::Choice {
                    options: ANY_COLOR.to_vec(),
                    count: 10,
                }),
            ),
        ]),
    )
}
