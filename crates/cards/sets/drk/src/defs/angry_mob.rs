use crate::helpers::*;
use crate::ids::ANGRY_MOB;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Angry Mob: Trample
// During your turn, Angry Mob's power and toughness are each equal to 2 plus the number of Swamps your opponents control. During turns other than yours, Angry Mob's power and toughness are each 2.
pub fn card() -> CardDefinition {
    let pt = || Amount::IfElse {
        condition: Box::new(Condition::YourTurn),
        then: Box::new(Amount::Plus(
            Box::new(count(
                ObjectFilter::permanent()
                    .subtype("Swamp")
                    .opponent_controls(),
            )),
            2,
        )),
        otherwise: Box::new(Amount::Fixed(2)),
    };
    CardDefinition::creature(ANGRY_MOB, "Angry Mob", "{2}{W}{W}", &["Human"], 0, 0)
        .star_pt(true, true)
        .with_keywords(&[Trample])
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: pt(),
                toughness: pt(),
            },
        ))
}
