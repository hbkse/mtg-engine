use crate::helpers::*;
use crate::ids::LUXA_RIVER_SHRINE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Luxa River Shrine: {1}, {T}: You gain 1 life. Put a brick counter on this artifact.
// {T}: You gain 2 life. Activate only if there are three or more brick counters on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LUXA_RIVER_SHRINE, "Luxa River Shrine", "{3}")
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            Effect::seq(vec![Effect::gain_life(1), put_counters(Objects::This, named("brick"), 1)]),
        )
        .with_text("{1}, {T}: You gain 1 life. Put a brick counter on this artifact."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::AmountAtLeast { amount: Amount::Quantity { of: Objects::This, what: Quantity::Counters(named("brick")) }, n: 3 }),
            ..ActivatedAbility::new(vec![Cost::Tap], vec![], Effect::gain_life(2))
        })
        .with_text("{T}: You gain 2 life. Activate only if there are three or more brick counters on this artifact."),
    )
}
