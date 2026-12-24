use crate::helpers::*;
use crate::ids::VICTOR_VALGAVOTHS_SENESCHAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Victor, Valgavoth's Seneschal: Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, surveil 2 if this is the first time this ability has resolved this turn. If it's the second time, each opponent discards a card. If it's the third time, put a creature card from a graveyard onto the battlefield under your control.
pub fn card() -> CardDefinition {
    let nth = |n: i32| Condition::AmountEquals {
        amount: Amount::ThisAbilityResolutionsThisTurn,
        n,
    };
    CardDefinition::creature(
        VICTOR_VALGAVOTHS_SENESCHAL,
        "Victor, Valgavoth's Seneschal",
        "{1}{W}{B}",
        &["Human", "Warlock"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            eerie(),
            vec![],
            Effect::seq(vec![
                Effect::when(nth(1), Effect::surveil(2)),
                Effect::when(nth(2), discard_for(1, PlayerRef::EachOpponent)),
                Effect::when(
                    nth(3),
                    Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                            1,
                        ).named("chosen"),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("chosen"),
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        },
                    ]),
                ),
            ]),
        )
        .with_text("Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, surveil 2 if this is the first time this ability has resolved this turn. If it's the second time, each opponent discards a card. If it's the third time, put a creature card from a graveyard onto the battlefield under your control."),
    )
}
