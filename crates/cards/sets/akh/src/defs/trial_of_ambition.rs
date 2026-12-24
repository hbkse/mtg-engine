use crate::ids::TRIAL_OF_AMBITION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Trial of Ambition: When this enchantment enters, target opponent sacrifices a creature of their choice.
// When a Cartouche you control enters, return this enchantment to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TRIAL_OF_AMBITION, "Trial of Ambition", "{1}{B}")
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![TargetSpec::opponent()], Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            })
                .with_text("When this enchantment enters, target opponent sacrifices a creature of their choice."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().subtype("Cartouche").you_control()),
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("When a Cartouche you control enters, return this enchantment to its owner's hand."),
        )
}
