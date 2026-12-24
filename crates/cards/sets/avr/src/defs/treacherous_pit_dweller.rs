use crate::ids::TREACHEROUS_PIT_DWELLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Treacherous Pit-Dweller: When this creature enters from a graveyard, target opponent gains control of it.
// Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREACHEROUS_PIT_DWELLER,
        "Treacherous Pit-Dweller",
        "{B}{B}",
        &["Demon"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::enters(ObjectFilter::attached_self())
                    .with(EventPredicate::From(FilterZone::Graveyard)),
            ),
            vec![TargetSpec::opponent()],
            Effect::GainControl {
                what: Objects::This,
                player: PlayerRef::Target(0),
                until_end_of_turn: false,
            },
        )
        .with_text(
            "When this creature enters from a graveyard, target opponent gains control of it.",
        ),
    )
    .with_ability(Ability::undying())
}
