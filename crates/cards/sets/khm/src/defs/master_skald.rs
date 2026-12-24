use crate::helpers::*;
use crate::ids::MASTER_SKALD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Master Skald: When this creature enters, you may exile a creature card from your graveyard. If you do, return target artifact or enchantment card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASTER_SKALD,
        "Master Skald",
        "{4}{W}",
        &["Dwarf", "Warrior"],
        4,
        4,
    )
    .with_ability(
        // The target is chosen as the trigger goes on the stack.
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .any_type(&[CardType::Artifact, CardType::Enchantment]),
            )],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: creature_card_in_your_graveyard(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("taken"),
                        n: 1,
                    },
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            ]),
        )
        .with_text("When this creature enters, you may exile a creature card from your graveyard. If you do, return target artifact or enchantment card from your graveyard to your hand."),
    )
}
