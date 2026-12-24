use crate::helpers::*;
use crate::ids::INTET_THE_DREAMER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, ResolutionCost,
};

// Intet, the Dreamer: Flying
// Whenever Intet deals combat damage to a player, you may pay {2}{U}. If you do, exile the top card of your library face down. You may look at that card for as long as it remains exiled. You may play that card without paying its mana cost for as long as Intet remains on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INTET_THE_DREAMER,
        "Intet, the Dreamer",
        "{3}{G}{U}{R}",
        &["Dragon"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{U}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::ExileFaceDown(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(1)),
                    }).named("exiled"),
                    Effect::MayLookWhileExiled {
                        what: Objects::named("exiled"),
                        player: PlayerRef::Controller,
                    },
                    // Rule 611.2b: for as long as Intet remains on the battlefield.
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::WhileSourceOnBattlefield,
                        free: true,
                        cast_only: false,
                        terms: PlayTerms::default(),
                    },
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever Intet deals combat damage to a player, you may pay {2}{U}. If you do, exile the top card of your library face down. You may look at that card for as long as it remains exiled. You may play that card without paying its mana cost for as long as Intet remains on the battlefield."),
    )
}
