use crate::helpers::*;
use crate::ids::ARCHMAGES_CHARM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Archmage's Charm: Choose one —
// • Counter target spell.
// • Target player draws two cards.
// • Gain control of target nonland permanent with mana value 1 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARCHMAGES_CHARM, "Archmage's Charm", "{U}{U}{U}").modal(vec![
        (vec![TargetSpec::spell()], Effect::counter(0)),
        (
            vec![TargetSpec::player()],
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        ),
        (
            vec![TargetSpec::object(nonland_permanent().max_mana_value(1))],
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        ),
    ])
}
