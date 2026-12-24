use crate::helpers::*;
use crate::ids::DISCONTINUITY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};

// Discontinuity: During your turn, this spell costs {2}{U}{U} less to cast.
// End the turn. (Exile all spells and abilities from the stack, including this card. The player whose turn it is discards down to their maximum hand size. Damage wears off, and "this turn" and "until end of turn" effects end.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISCONTINUITY, "Discontinuity", "{3}{U}{U}{U}")
        .with_ability(Ability::CostsLessMana {
            mana: cost("{2}{U}{U}"),
            times: Amount::IfElse {
                condition: Box::new(Condition::YourTurn),
                then: Box::new(Amount::Fixed(1)),
                otherwise: Box::new(Amount::Fixed(0)),
            },
        })
        .spell(vec![], Effect::EndTheTurn)
}
