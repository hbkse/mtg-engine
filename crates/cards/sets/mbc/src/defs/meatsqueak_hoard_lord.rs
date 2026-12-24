use crate::helpers::*;
use crate::ids::MEATSQUEAK_HOARD_LORD;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Meatsqueak, Hoard Lord: Whenever another creature dies, create a Food token. This ability triggers only once each turn. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// For every seven Foods you control, Squirrels you control get +3/+3.
pub fn card() -> CardDefinition {
    // Three for each full seven Foods.
    let bonus = || {
        Amount::Scaled(
            Box::new(Amount::DividedBy {
                of: Box::new(count(
                    ObjectFilter::permanent().subtype("Food").you_control(),
                )),
                divisor: 7,
                round_up: false,
            }),
            3,
        )
    };
    CardDefinition::creature(MEATSQUEAK_HOARD_LORD, "Meatsqueak, Hoard Lord", "{2}{G}", &["Squirrel"], 2, 3)
        .legendary()
        .with_ability(
            Ability::triggered_once_per_turn(
                Trigger::dies(ObjectFilter::creature().other()),
                vec![],
                create_food(),
            )
            .with_text("Whenever another creature dies, create a Food token. This ability triggers only once each turn."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::permanent().subtype("Squirrel").you_control(),
            power: bonus(),
            toughness: bonus(),
        }))
}
