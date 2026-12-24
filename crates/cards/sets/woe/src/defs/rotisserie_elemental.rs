use crate::helpers::*;
use crate::ids::ROTISSERIE_ELEMENTAL;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Effect, Objects, PlayUntil, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::ObjectFilter;

// Rotisserie Elemental: Menace
// Whenever this creature deals combat damage to a player, put a skewer counter on this creature. Then you may sacrifice it. If you do, exile the top X cards of your library, where X is the number of skewer counters on this creature. You may play those cards this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROTISSERIE_ELEMENTAL,
        "Rotisserie Elemental",
        "{R}",
        &["Elemental"],
        1,
        1,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, named("skewer"), 1),
                // Rule 608.2h: X is fixed now, before it's sacrificed.
                Effect::SetX(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("skewer")),
                }),
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::attached_self(),
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        Effect::exile(Objects::TopOfLibrary {
                            of: PlayerRef::Controller,
                            count: Box::new(Amount::X),
                        }).named("exiled"),
                        Effect::MayPlay {
                            what: Objects::named("exiled"),
                            choose: None,
                            until: PlayUntil::EndOfTurn,
                            free: false,
                            cast_only: false,
                            terms: Default::default(),
                        },
                    ]))),
                    otherwise: None,
                },
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, put a skewer counter on this creature. Then you may sacrifice it. If you do, exile the top X cards of your library, where X is the number of skewer counters on this creature. You may play those cards this turn."),
    )
}
