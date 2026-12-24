use crate::helpers::*;
use crate::ids::REDISCOVER_THE_WAY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rediscover the Way: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order.
// III — Whenever you cast a noncreature spell this turn, target creature you control gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(REDISCOVER_THE_WAY, "Rediscover the Way", "{U}{R}{W}")
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(3),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                },
            )
            .with_text("I, II — Look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::delayed_targeting(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::casts(
                        Who::You,
                        noncreature_spell(),
                    ))),
                    vec![TargetSpec::creature().you_control()],
                    Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
                ),
            )
            .with_text("III — Whenever you cast a noncreature spell this turn, target creature you control gains double strike until end of turn."),
        )
}
