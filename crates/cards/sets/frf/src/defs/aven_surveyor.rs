use crate::helpers::*;
use crate::ids::AVEN_SURVEYOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aven Surveyor: Flying
// When this creature enters, choose one —
// • Put a +1/+1 counter on this creature.
// • Return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AVEN_SURVEYOR, "Aven Surveyor", "{3}{U}{U}", &["Bird", "Scout"], 2, 2)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![], plus_one_counter(Objects::This)),
                (vec![TargetSpec::creature()], Effect::ReturnToHand(Objects::Target(0))),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Put a +1/+1 counter on this creature.\n• Return target creature to its owner's hand."),
    )
}
