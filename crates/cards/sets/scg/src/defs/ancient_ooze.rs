use crate::helpers::*;
use crate::ids::ANCIENT_OOZE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ancient Ooze: Ancient Ooze's power and toughness are each equal to the total mana value of other creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANCIENT_OOZE, "Ancient Ooze", "{5}{G}{G}", &["Ooze"], 0, 0)
        .star_pt(true, true)
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: others(),
                toughness: others(),
            },
        ))
}

fn others() -> Amount {
    Amount::Aggregate {
        over: Objects::Matching(creatures_you_control().other()),
        what: Aggregate::TotalManaValue,
    }
}
