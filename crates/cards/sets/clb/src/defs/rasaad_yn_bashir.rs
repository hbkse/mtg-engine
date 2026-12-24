use crate::helpers::*;
use crate::ids::RASAAD_YN_BASHIR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};

// Rasaad yn Bashir: Each creature you control assigns combat damage equal to its toughness rather than its power.
// Whenever Rasaad yn Bashir attacks, if you have the initiative, double the toughness of each creature you control until end of turn.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RASAAD_YN_BASHIR,
        "Rasaad yn Bashir",
        "{2}{W}",
        &["Human", "Monk"],
        0,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::ChooseABackground])
    .with_ability(Ability::Static(
        StaticAbility::AssignCombatDamageByToughness {
            filter: creatures_you_control(),
        },
    ))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::you_have_the_initiative(),
            vec![],
            // Rule 701.10b: each creature gets +0/+X, its own toughness.
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(0),
                toughness: Amount::Quantity {
                    of: Objects::Affected,
                    what: Quantity::Toughness,
                },
            },
        )
        .with_text("Whenever Rasaad yn Bashir attacks, if you have the initiative, double the toughness of each creature you control until end of turn."),
    )
}
