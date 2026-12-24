use crate::helpers::*;
use crate::ids::MYCOID_SHEPHERD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mycoid Shepherd: Whenever this creature or another creature you control with power 5 or greater dies, you may gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYCOID_SHEPHERD, "Mycoid Shepherd", "{1}{G}{G}{W}", &["Fungus"], 5, 4).with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                creatures_you_control().min_power(5).other(),
            ])),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(5)),
            },
        )
        .with_text("Whenever this creature or another creature you control with power 5 or greater dies, you may gain 5 life."),
    )
}
