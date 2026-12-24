use crate::helpers::*;
use crate::ids::SAND_STRANGLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sand Strangler: When this creature enters, if you control a Desert or there is a Desert card in your graveyard, you may have this creature deal 3 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAND_STRANGLER, "Sand Strangler", "{3}{R}", &["Beast"], 3, 3)
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Any(vec![
        control_at_least(ObjectFilter::permanent().subtype("Desert"), 1),
        Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_graveyard().you_own().subtype("Desert")),
            n: 1,
        },
    ]),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::damage(3, 0)),
            },
        )
        .with_text("When this creature enters, if you control a Desert or there is a Desert card in your graveyard, you may have this creature deal 3 damage to target creature."),
    )
}
