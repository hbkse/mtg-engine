use crate::helpers::*;
use crate::ids::AKOUM_BATTLESINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Akoum Battlesinger: Haste
// Whenever this creature or another Ally you control enters, you may have Ally creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKOUM_BATTLESINGER,
        "Akoum Battlesinger",
        "{1}{R}",
        &["Human", "Berserker", "Ally"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        // "This creature" whether or not it's an Ally then, or another Ally
        // you control.
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Pump {
                    what: Objects::Matching(creatures_you_control().subtype("Ally")),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                }),
            },
        )
        .with_text("Whenever this creature or another Ally you control enters, you may have Ally creatures you control get +1/+0 until end of turn."),
    )
}
