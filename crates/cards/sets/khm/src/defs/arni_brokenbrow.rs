use crate::helpers::*;
use crate::ids::ARNI_BROKENBROW;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Arni Brokenbrow: Haste
// Boast — {1}: You may have Arni's base power become 1 plus the greatest power among other creatures you control until end of turn. (Activate only if this creature attacked this turn and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARNI_BROKENBROW,
        "Arni Brokenbrow",
        "{2}{R}",
        &["Human", "Berserker"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(
        // Rules 613.4b / 608.2h: the greatest power is read as it resolves
        // (0 with no other creature: base power 1).
        Ability::boast(
            vec![mana("{1}")],
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::set_base_power(
                    Objects::This,
                    Amount::Plus(
                        Box::new(Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::creature().you_control().other(),
                            ),
                            what: Aggregate::GreatestPower,
                        }),
                        1,
                    ),
                    true,
                )),
            },
        )
        .with_text("Boast — {1}: You may have Arni's base power become 1 plus the greatest power among other creatures you control until end of turn."),
    )
}
