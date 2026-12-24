use crate::helpers::*;
use crate::ids::THE_DEATH_OF_GWEN_STACY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Death of Gwen Stacy: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Destroy target creature.
// II — Each player may discard a card. Each player who doesn't loses 3 life.
// III — Exile any number of target players' graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_DEATH_OF_GWEN_STACY, "The Death of Gwen Stacy", "{2}{B}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("I — Destroy target creature."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::PayOrElse {
                        payer: PlayerRef::ThatPlayer,
                        cost: ResolutionCost::Discard { count: 1 },
                        then: None,
                        otherwise: Some(Box::new(lose(3, PlayerRef::ThatPlayer))),
                    }),
                },
            )
            .with_text(
                "II — Each player may discard a card. Each player who doesn't loses 3 life.",
            ),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::player().any_number()],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachTargetPlayer,
                    effect: Box::new(Effect::exile(Objects::Matching(
                        ObjectFilter::card_in_graveyard().controlled_by_that_player(),
                    ))),
                },
            )
            .with_text("III — Exile any number of target players' graveyards."),
        )
}
