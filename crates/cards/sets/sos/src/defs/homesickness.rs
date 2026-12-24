use crate::helpers::*;
use crate::ids::HOMESICKNESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Homesickness: Target player draws two cards. Tap up to two target creatures. Put a stun counter on each of them. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(HOMESICKNESS, "Homesickness", "{4}{U}{U}").spell(
        vec![
            TargetSpec::player(),
            TargetSpec::creature().optional().separate_word(),
            TargetSpec::creature().optional(),
        ],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
            tap_and_stun_counters(Objects::Target(1), Amount::Fixed(1)),
            tap_and_stun_counters(Objects::Target(2), Amount::Fixed(1)),
        ]),
    )
}
