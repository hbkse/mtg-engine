use crate::helpers::*;
use crate::ids::MARK_OF_THE_ONI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Mark of the Oni: Enchant creature
// You control enchanted creature.
// At the beginning of the end step, if you control no Demons, sacrifice this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MARK_OF_THE_ONI,
        "Mark of the Oni",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            you_control_no("Demon"),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text(
            "At the beginning of the end step, if you control no Demons, sacrifice this Aura.",
        ),
    )
}
