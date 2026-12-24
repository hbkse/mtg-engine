use crate::helpers::*;
use crate::ids::GLIMMERVOID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::turn::Step;

// Glimmervoid: At the beginning of the end step, if you control no artifacts, sacrifice this land.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    let no_artifacts = || Condition::AmountEquals {
        amount: artifacts_you_control(),
        n: 0,
    };
    CardDefinition::land(GLIMMERVOID, "Glimmervoid")
.with_ability(Ability::triggered_if(Trigger::step_begins(Step::End, Who::Any), no_artifacts(), vec![], Effect::sacrifice(Objects::This)).with_text("At the beginning of the end step, if you control no artifacts, sacrifice this land."))
.with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
