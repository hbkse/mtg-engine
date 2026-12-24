use crate::helpers::*;
use crate::ids::DAUNTLESS_DOURBARK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dauntless Dourbark: Dauntless Dourbark's power and toughness are each equal to the number of Forests you control plus the number of Treefolk you control.
// This creature has trample as long as you control another Treefolk.
pub fn card() -> CardDefinition {
    // A Forest Treefolk counts twice: two separate counts.
    let total = || {
        Amount::Minus(
            Box::new(count(
                ObjectFilter::permanent().subtype("Forest").you_control(),
            )),
            Box::new(Amount::Scaled(
                Box::new(count(
                    ObjectFilter::permanent().subtype("Treefolk").you_control(),
                )),
                -1,
            )),
        )
    };
    CardDefinition::creature(
        DAUNTLESS_DOURBARK,
        "Dauntless Dourbark",
        "{3}{G}",
        &["Treefolk", "Warrior"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: total(),
            toughness: total(),
        },
    ))
    .with_ability(self_static(
        you_control_one(ObjectFilter::permanent().subtype("Treefolk").other()),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
}
