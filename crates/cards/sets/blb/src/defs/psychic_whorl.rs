use crate::helpers::*;
use crate::ids::PSYCHIC_WHORL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Psychic Whorl: Target opponent discards two cards. Then if you control a Rat, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PSYCHIC_WHORL, "Psychic Whorl", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            discard_for(2, PlayerRef::Target(0)),
            Effect::when(
                you_control_one(ObjectFilter::permanent().subtype("Rat").you_control()),
                Effect::surveil(2),
            ),
        ]),
    )
}
