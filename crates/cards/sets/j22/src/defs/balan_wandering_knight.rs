use crate::helpers::*;
use crate::ids::BALAN_WANDERING_KNIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Balan, Wandering Knight: First strike
// Balan has double strike as long as two or more Equipment are attached to it.
// {1}{W}: Attach all Equipment you control to Balan.
pub fn card() -> CardDefinition {
    let equipment = || ObjectFilter::permanent().subtype("Equipment");
    CardDefinition::creature(
        BALAN_WANDERING_KNIGHT,
        "Balan, Wandering Knight",
        "{2}{W}{W}",
        &["Cat", "Knight"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    // Any player's Equipment counts.
    .with_ability(self_static(
        Condition::AmountAtLeast {
            amount: count(equipment().attached_to_this()),
            n: 2,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![],
            Effect::Attach {
                what: Objects::Matching(equipment().you_control()),
                to: Objects::This,
            },
        )
        .with_text("{1}{W}: Attach all Equipment you control to Balan."),
    )
}
