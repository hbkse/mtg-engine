use crate::helpers::*;
use crate::ids::RENO_AND_RUDE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, ResolutionCost,
};

// Reno and Rude: Menace
// Whenever Reno and Rude deals combat damage to a player, exile the top card of that player's library. Then you may sacrifice another creature or artifact. If you do, you may play the exiled card this turn, and mana of any type can be spent to cast it.
pub fn card() -> CardDefinition {
    let that_player = PlayerRef::Triggering;
    CardDefinition::creature(
        RENO_AND_RUDE,
        "Reno and Rude",
        "{1}{B}",
        &["Human", "Assassin"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: that_player,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                // Rule 608.2c: "the exiled card", after the sacrifice moved
                // something else.
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: artifact_or_creature().you_control().other(),
                    },
                    then: Some(Box::new(Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms {
                            any_mana: true,
                            ..Default::default()
                        },
                    })),
                    otherwise: None,
                },
            ]),
        )
        .with_text("Whenever Reno and Rude deals combat damage to a player, exile the top card of that player's library. Then you may sacrifice another creature or artifact. If you do, you may play the exiled card this turn, and mana of any type can be spent to cast it."),
    )
}
