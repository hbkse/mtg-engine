use crate::helpers::*;
use crate::ids::CYTOPLAST_MANIPULATOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cytoplast Manipulator: Graft 2 (This creature enters with two +1/+1 counters on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)
// {U}, {T}: Gain control of target creature with a +1/+1 counter on it for as long as this creature remains on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CYTOPLAST_MANIPULATOR,
        "Cytoplast Manipulator",
        "{2}{U}{U}",
        &["Human", "Wizard", "Mutant"],
        0,
        0,
    )
    .graft(2)
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne),
            )],
            // The control lasts even if the counter goes (rule 611.2b).
            Effect::ForAsLongAs {
                condition: ForAsLongAs::SourceRemainsOnBattlefield,
                effect: Box::new(Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    // `ForAsLongAs` replaces the "until end of turn" duration.
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("{U}, {T}: Gain control of target creature with a +1/+1 counter on it for as long as this creature remains on the battlefield."),
    )
}
