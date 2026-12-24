use crate::helpers::*;
use crate::ids::CHOCOBO_KICK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chocobo Kick: Kicker—Return a land you control to its owner's hand. (You may return a land you control to its owner's hand in addition to any other costs as you cast this spell.)
// Target creature you control deals damage equal to its power to target creature an opponent controls. If this spell was kicked, the creature you control deals twice that much damage instead.
pub fn card() -> CardDefinition {
    let twice = Effect::DealDamage {
        from: Objects::Target(0),
        to: DamageTo::Target(1),
        amount: Amount::Scaled(
            Box::new(Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            }),
            2,
        ),
    };
    CardDefinition::sorcery(CHOCOBO_KICK, "Chocobo Kick", "{1}{G}")
        .with_ability(Ability::kicker_with(vec![Cost::return_permanent(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )]))
        .spell(
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(opponents_creature()),
            ],
            // Rule 614.15: "instead" when kicked is a self-replacement.
            Effect::if_else(Condition::Kicked, twice, deals_its(0, 1, Quantity::Power)),
        )
}
