use crate::helpers::*;
use crate::ids::GWYLLION_HEDGE_MAGE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Gwyllion Hedge-Mage: When this creature enters, if you control two or more Plains, you may create a 1/1 white Kithkin Soldier creature token.
// When this creature enters, if you control two or more Swamps, you may put a -1/-1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GWYLLION_HEDGE_MAGE, "Gwyllion Hedge-Mage", "{2}{W/B}", &["Hag", "Wizard"], 2, 2)
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                control_at_least(ObjectFilter::permanent().with_type(CardType::Land).subtype("Plains"), 2),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::create_tokens(
                        token("eve", token_ids::KITHKIN_SOLDIER),
                        1,
                    )),
                },
            )
            .with_text("When this creature enters, if you control two or more Plains, you may create a 1/1 white Kithkin Soldier creature token."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                control_at_least(ObjectFilter::permanent().with_type(CardType::Land).subtype("Swamp"), 2),
                vec![TargetSpec::creature()],
                Effect::Optional {
                    effect: Box::new(Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::MinusOneMinusOne,
                        count: Amount::Fixed(1),
                    }),
                },
            )
            .with_text("When this creature enters, if you control two or more Swamps, you may put a -1/-1 counter on target creature."),
        )
}
