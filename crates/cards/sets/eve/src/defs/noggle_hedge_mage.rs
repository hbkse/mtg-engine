use crate::helpers::*;
use crate::ids::NOGGLE_HEDGE_MAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Noggle Hedge-Mage: When this creature enters, if you control two or more Islands, you may tap two target permanents.
// When this creature enters, if you control two or more Mountains, you may have this creature deal 2 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOGGLE_HEDGE_MAGE,
        "Noggle Hedge-Mage",
        "{2}{U/R}",
        &["Noggle", "Wizard"],
        2,
        2,
    )
    .with_ability(
        // Rule 603.4: an intervening "if"; the targets are required, the
        // effect is chosen on resolution.
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(ObjectFilter::permanent().with_type(CardType::Land).subtype("Island"), 2),
            vec![TargetSpec::object(ObjectFilter::permanent()).exactly(Amount::Fixed(2))],
            Effect::Optional {
                effect: Box::new(Effect::Tap(Objects::EachTarget)),
            },
        )
        .with_text("When this creature enters, if you control two or more Islands, you may tap two target permanents."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(ObjectFilter::permanent().with_type(CardType::Land).subtype("Mountain"), 2),
            vec![TargetSpec::player_or_planeswalker()],
            Effect::Optional {
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(2),
                }),
            },
        )
        .with_text("When this creature enters, if you control two or more Mountains, you may have this creature deal 2 damage to target player or planeswalker."),
    )
}
