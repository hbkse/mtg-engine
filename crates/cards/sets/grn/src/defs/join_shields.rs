use crate::helpers::*;
use crate::ids::JOIN_SHIELDS;
use mtg_engine_core::ability::Keyword::{Hexproof, Indestructible};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Join Shields: Untap all creatures you control. They gain hexproof and indestructible until end of turn. (They can't be the targets of spells or abilities your opponents control. Damage and effects that say "destroy" don't destroy them.)
pub fn card() -> CardDefinition {
    let mine = || Objects::Matching(creatures_you_control());
    CardDefinition::instant(JOIN_SHIELDS, "Join Shields", "{3}{G}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Untap(mine()),
            Effect::gain_keyword(mine(), Hexproof),
            Effect::gain_keyword(mine(), Indestructible),
        ]),
    )
}
