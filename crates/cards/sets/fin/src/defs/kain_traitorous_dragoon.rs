use crate::helpers::*;
use crate::ids::KAIN_TRAITOROUS_DRAGOON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Kain, Traitorous Dragoon: Jump — During your turn, Kain has flying.
// Whenever Kain deals combat damage to a player, that player gains control of Kain. If they do, you draw that many cards, create that many tapped Treasure tokens, then lose that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAIN_TRAITOROUS_DRAGOON,
        "Kain, Traitorous Dragoon",
        "{2}{B}",
        &["Human", "Knight"],
        2,
        4,
    )
    .legendary()
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
    .with_ability(
        Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![], Effect::seq(vec![
            Effect::GainControl {
                what: Objects::This,
                player: PlayerRef::Triggering,
                until_end_of_turn: false,
            },
            // "If they do": check control really changed.
            Effect::when(
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent()
                        .controlled_by(ControllerFilter::TriggeringPlayer),
                },
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::EventAmount,
                    },
                    Effect::CreateTokens {
                        player: PlayerRef::Controller,
                        token: Box::new(token("fin", token_ids::TREASURE)),
                        count: Amount::EventAmount,
                        tapped: true,
                        counters: vec![],
                        attached_to: None,
                    },
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: Amount::EventAmount,
                    },
                ]),
            ),
        ]))
        .with_text("Whenever Kain deals combat damage to a player, that player gains control of Kain. If they do, you draw that many cards, create that many tapped Treasure tokens, then lose that much life."),
    )
}
