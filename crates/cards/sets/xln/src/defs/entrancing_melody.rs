use crate::ids::ENTRANCING_MELODY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Entrancing Melody: Gain control of target creature with mana value X.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENTRANCING_MELODY, "Entrancing Melody", "{X}{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().mana_value_amount(Amount::X),
        )],
        Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            until_end_of_turn: false,
        },
    )
}
