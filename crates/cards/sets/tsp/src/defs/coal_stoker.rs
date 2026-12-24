use crate::ids::COAL_STOKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Coal Stoker: When this creature enters, if you cast it from your hand, add {R}{R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COAL_STOKER, "Coal Stoker", "{3}{R}", &["Elemental"], 3, 3)
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::CastFromHand,
                vec![],
                Effect::produce(ManaProduce::Fixed(vec![
                    ManaType::Red,
                    ManaType::Red,
                    ManaType::Red,
                ])),
            )
            .with_text("When this creature enters, if you cast it from your hand, add {R}{R}{R}."),
        )
}
