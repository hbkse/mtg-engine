use crate::helpers::*;
use crate::ids::KAITOS_PURSUIT;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kaito's Pursuit: Target player discards two cards. Ninjas and Rogues you control gain menace until end of turn. (They can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KAITOS_PURSUIT, "Kaito's Pursuit", "{2}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            discard_for(2, PlayerRef::Target(0)),
            Effect::gain_keyword(
                Objects::Matching(
                    ObjectFilter::permanent()
                        .subtype("Ninja")
                        .subtype("Rogue")
                        .you_control(),
                ),
                Menace,
            ),
        ]),
    )
}
