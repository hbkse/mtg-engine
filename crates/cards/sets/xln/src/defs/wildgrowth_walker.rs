use crate::helpers::*;
use crate::ids::WILDGROWTH_WALKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wildgrowth Walker: Whenever a creature you control explores, put a +1/+1 counter on this creature and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDGROWTH_WALKER,
        "Wildgrowth Walker",
        "{1}{G}",
        &["Elemental"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::explores(ObjectFilter::creature().you_control()),
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                Effect::gain_life(3),
            ]),
        )
        .with_text("Whenever a creature you control explores, put a +1/+1 counter on this creature and you gain 3 life."),
    )
}
