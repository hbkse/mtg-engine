use crate::helpers::*;
use crate::ids::BRASSS_TUNNEL_GRINDER_TECUTLAN_THE_SEARING_RIFT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Brass's Tunnel-Grinder: When Brass's Tunnel-Grinder enters, discard any number of cards, then draw that many cards plus one.
// At the beginning of your end step, if you descended this turn, put a bore counter on Brass's Tunnel-Grinder. Then if there are three or more bore counters on it, remove those counters and transform it. (You descended if a permanent card was put into your graveyard from anywhere.)
// // Tecutlan, the Searing Rift: (Transforms from Brass's Tunnel-Grinder.)
// {T}: Add {R}.
// Whenever you cast a permanent spell using mana produced by Tecutlan, discover X, where X is that spell's mana value.
pub fn card() -> CardDefinition {
    let bore_counters = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("bore")),
    };
    CardDefinition::artifact(
        BRASSS_TUNNEL_GRINDER_TECUTLAN_THE_SEARING_RIFT,
        "Brass's Tunnel-Grinder",
        "{2}{R}",
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::DiscardAnyNumber {
                player: PlayerRef::Controller,
                max: None,
            }.named("discarded"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Plus(Box::new(Amount::named("discarded")), 1),
            },
        ]))
        .with_text("When Brass's Tunnel-Grinder enters, discard any number of cards, then draw that many cards plus one."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::descended_this_turn(),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, named("bore"), 1),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: bore_counters(),
                        n: 3,
                    },
                    Effect::seq(vec![
                        Effect::RemoveCounters {
                            from: Objects::This,
                            counter: named("bore"),
                            count: bore_counters(),
                        },
                        Effect::Transform(Objects::This),
                    ]),
                ),
            ]),
        )
        .with_text("At the beginning of your end step, if you descended this turn, put a bore counter on Brass's Tunnel-Grinder. Then if there are three or more bore counters on it, remove those counters and transform it."),
    )
    .with_back_face(
        CardDefinition::land(
            BRASSS_TUNNEL_GRINDER_TECUTLAN_THE_SEARING_RIFT,
            "Tecutlan, the Searing Rift",
        )
        .legendary()
        .with_subtypes(&["Cave"])
        .with_ability(Ability::tap_for_mana(ManaType::Red))
        .with_ability(
            Ability::triggered_if(
                Trigger::you_cast(ObjectFilter::spell().any_type(&CardType::PERMANENT_TYPES)),
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ManaFromSourcesSpentToCast(ObjectFilter::attached_self()),
                    },
                    n: 1,
                },
                vec![],
                Effect::discover(
                    PlayerRef::Controller,
                    Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ManaValue,
                    },
                ),
            )
            .with_text("Whenever you cast a permanent spell using mana produced by Tecutlan, discover X, where X is that spell's mana value."),
        ),
    )
}
