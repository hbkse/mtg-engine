use crate::helpers::*;
use crate::ids::THE_RUINOUS_WRECKING_CREW;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Ruinous Wrecking Crew: The Ruinous Wrecking Crew enters with X +1/+1 counters on it.
// When The Ruinous Wrecking Crew enters, choose up to X —
// • Discard a card, then draw a card.
// • Target opponent loses 2 life.
// • Destroy target token.
// • Each player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_RUINOUS_WRECKING_CREW,
        "The Ruinous Wrecking Crew",
        "{X}{B}{R}",
        &["Human", "Villain"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(
        // Rules 700.2d, 107.3m: X is the value it was cast with.
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![], Effect::seq(vec![discard(1), Effect::draw(1)])),
                (vec![TargetSpec::opponent()], lose(2, PlayerRef::Target(0))),
                (
                    vec![TargetSpec::object(ObjectFilter::permanent().token(true))],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![],
                    Effect::PlayerSacrifices {
                        player: PlayerRef::EachPlayer,
                        filter: ObjectFilter::creature(),
                        count: Amount::Fixed(1),
                    },
                ),
            ],
            false,
        )
        .choosing_amount(Amount::Quantity {
            of: Objects::This,
            what: Quantity::ValueOfX,
        })
        .choosing_up_to()
        .with_text("When The Ruinous Wrecking Crew enters, choose up to X —\n• Discard a card, then draw a card.\n• Target opponent loses 2 life.\n• Destroy target token.\n• Each player sacrifices a creature of their choice."),
    )
}
