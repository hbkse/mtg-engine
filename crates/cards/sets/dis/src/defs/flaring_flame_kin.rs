use crate::helpers::*;
use crate::ids::FLARING_FLAME_KIN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Flaring Flame-Kin: As long as this creature is enchanted, it gets +2/+2, has trample, and has "{R}: This creature gets +1/+0 until end of turn."
pub fn card() -> CardDefinition {
    let enchanted = || Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::creature().enchanted(true),
    };
    CardDefinition::creature(
        FLARING_FLAME_KIN,
        "Flaring Flame-Kin",
        "{2}{R}",
        &["Elemental", "Warrior"],
        2,
        2,
    )
    .with_ability(self_static(
        enchanted(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(self_static(
        enchanted(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
    .with_ability(self_static(
        enchanted(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(
                Ability::activated(
                    vec![mana("{R}")],
                    vec![],
                    Effect::Pump {
                        what: Objects::This,
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(0),
                    },
                )
                .with_text("{R}: This creature gets +1/+0 until end of turn."),
            ),
        },
    ))
}
