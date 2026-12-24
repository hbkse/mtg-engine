use crate::helpers::*;
use crate::ids::WHITE_WIDOW_FREE_AGENT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// White Widow, Free Agent: When White Widow enters, choose one —
// • Put a +1/+1 counter on each of up to two target creatures.
// • Return target artifact or enchantment card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHITE_WIDOW_FREE_AGENT,
        "White Widow, Free Agent",
        "{3}{W}",
        &["Human", "Hero", "Villain"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
                    plus_one_counter(Objects::EachTarget),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .you_control()
                            .any_type(&[Artifact, Enchantment]),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("When White Widow enters, choose one —\n• Put a +1/+1 counter on each of up to two target creatures.\n• Return target artifact or enchantment card from your graveyard to your hand."),
    )
}
