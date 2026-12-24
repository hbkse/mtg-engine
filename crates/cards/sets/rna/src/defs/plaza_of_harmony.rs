use crate::helpers::*;
use crate::ids::PLAZA_OF_HARMONY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;
// Plaza of Harmony: When this land enters, if you control two or more Gates, you gain 3 life.
// {T}: Add {C}.
// {T}: Add one mana of any type that a Gate you control could produce.
pub fn card() -> CardDefinition {
    let gates = || ObjectFilter::permanent().subtype("Gate").you_control();
    CardDefinition::land(PLAZA_OF_HARMONY, "Plaza of Harmony")
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                control_at_least(gates(), 2),
                vec![],
                Effect::gain_life(3),
            )
            .with_text("When this land enters, if you control two or more Gates, you gain 3 life."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::could_produce(gates(), false)),
        ))
}
