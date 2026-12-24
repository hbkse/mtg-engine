use crate::helpers::*;
use crate::ids::EARTHSHAPE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};

// Earthshape: Earthbend 3. Then each creature you control with power less than or equal to that land's power gains hexproof and indestructible until end of turn. You gain hexproof until end of turn.
pub fn card() -> CardDefinition {
    // Rule 608.2h: the land's power once it's a creature with its counters,
    // so the land is one of these creatures itself.
    let those = || {
        Objects::Matching(creatures_you_control().max_power_amount(Amount::Quantity {
            of: Objects::Target(0),
            what: Quantity::Power,
        }))
    };
    CardDefinition::instant(EARTHSHAPE, "Earthshape", "{2}{W}").spell(
        vec![land_you_control()],
        Effect::seq(vec![
            Effect::earthbend(0, 3),
            Effect::gain_keyword(those(), Keyword::Hexproof),
            Effect::gain_keyword(those(), Keyword::Indestructible),
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::you_have(
                Ability::Keyword(Keyword::Hexproof),
            ))]),
        ]),
    )
}
