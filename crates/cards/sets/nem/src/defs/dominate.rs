use crate::ids::DOMINATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dominate: Gain control of target creature with mana value X or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DOMINATE, "Dominate", "{X}{1}{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().max_mana_value_amount(Amount::X),
        )],
        // No duration: it lasts (rule 611.2a).
        Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            until_end_of_turn: false,
        },
    )
}
