use crate::helpers::*;
use crate::ids::UGIN_THE_INEFFABLE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Ugin, the Ineffable: Colorless spells you cast cost {2} less to cast.
// +1: Exile the top card of your library face down and look at it. Create a 2/2 colorless Spirit creature token. When that token leaves the battlefield, put the exiled card into your hand.
// −3: Destroy target permanent that's one or more colors.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        UGIN_THE_INEFFABLE,
        "Ugin, the Ineffable",
        "{6}",
        "Ugin",
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().colorless(),
        amount: 2,
        per: None,
    }))
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                // Rule 406.3: its controller may keep looking at it.
                Effect::ExileFaceDown(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::MayLookWhileExiled {
                    what: Objects::named("exiled"),
                    player: PlayerRef::Controller,
                },
                Effect::create_tokens(token("war", token_ids::SPIRIT_2_2_COLORLESS), 1)
                    .named("created"),
                // Rules 603.6c / 603.7c: whichever way that token leaves,
                // whether or not Ugin is still there.
                Effect::Delayed {
                    at: DelayedAt::LeavesBattlefield {
                        target: Objects::named("created"),
                        to_graveyard: true,
                        to_exile: true,
                        elsewhere: true,
                    },
                    effect: Box::new(Effect::ReturnToHand(Objects::named("exiled"))),
                    targets: vec![],
                    this_turn: false,
                },
            ]),
        )
        .with_text("+1: Exile the top card of your library face down and look at it. Create a 2/2 colorless Spirit creature token. When that token leaves the battlefield, put the exiled card into your hand."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(ObjectFilter::permanent().with(Predicate::ColorCount {
                min: Some(1),
                max: None,
            }))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("−3: Destroy target permanent that's one or more colors."),
    )
}
