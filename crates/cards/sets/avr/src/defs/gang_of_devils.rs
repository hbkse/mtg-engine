use crate::ids::GANG_OF_DEVILS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gang of Devils: When this creature dies, it deals 3 damage divided as you choose among one, two, or three targets.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GANG_OF_DEVILS, "Gang of Devils", "{5}{R}", &["Devil"], 3, 3).with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::any_target().divided_among_at_most(3, 3)],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
        .with_text("When this creature dies, it deals 3 damage divided as you choose among one, two, or three targets."),
    )
}
