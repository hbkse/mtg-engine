use crate::helpers::*;
use crate::ids::EASTFARTHING_FARMER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Eastfarthing Farmer: When this creature enters, create a Food token. When you do, target creature you control gets +1/+1 until end of turn for each Food you control. (A Food token is an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(EASTFARTHING_FARMER, "Eastfarthing Farmer", "{2}{W}", &["Halfling", "Peasant"], 2, 3).with_ability(
    Ability::when_enters(Effect::seq(vec![
        Effect::create_tokens(token("ltr", token_ids::FOOD), 1).named("food"),
        // Rule 603.12: a reflexive trigger, if a token was created.
        Effect::when(
            Condition::AmountAtLeast {
                amount: Amount::named("food"),
                n: 1,
            },
            Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::object(creatures_you_control())],
                effect: Box::new(Effect::Pump {
                    what: Objects::Target(0),
                    power: foods_you_control(),
                    toughness: foods_you_control(),
                }),
            },
        ),
    ]))
    .with_text("When this creature enters, create a Food token. When you do, target creature you control gets +1/+1 until end of turn for each Food you control."),
)
}

/// "For each Food you control".
fn foods_you_control() -> Amount {
    count(ObjectFilter::permanent().you_control().subtype("Food"))
}
