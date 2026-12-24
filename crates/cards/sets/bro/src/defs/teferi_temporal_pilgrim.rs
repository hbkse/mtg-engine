use crate::helpers::*;
use crate::ids::TEFERI_TEMPORAL_PILGRIM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Teferi, Temporal Pilgrim: Whenever you draw a card, put a loyalty counter on Teferi.
// 0: Draw a card.
// −2: Create a 2/2 blue Spirit creature token with vigilance and "Whenever you draw a card, put a +1/+1 counter on this token."
// −12: Target opponent chooses a permanent they control and returns it to its owner's hand. Then they shuffle each nonland permanent they control into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        TEFERI_TEMPORAL_PILGRIM,
        "Teferi, Temporal Pilgrim",
        "{3}{U}{U}",
        "Teferi",
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            put_counters(Objects::This, CounterKind::Loyalty, 1),
        )
        .with_text("Whenever you draw a card, put a loyalty counter on Teferi."),
    )
    .with_ability(Ability::loyalty(0, vec![], Effect::draw(1)).with_text("0: Draw a card."))
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::create_tokens(token("bro", token_ids::SPIRIT_2_2_BLUE), 1),
        )
        .with_text("−2: Create a 2/2 blue Spirit creature token with vigilance and \"Whenever you draw a card, put a +1/+1 counter on this token.\""),
    )
    .with_ability(
        Ability::loyalty(
            -12,
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Target(0),
                    filter: ObjectFilter::permanent()
                        .controlled_by(ControllerFilter::TargetPlayer(0)),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }.named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
                Effect::PutIntoLibrary {
                    what: Objects::Matching(
                        nonland_permanent().controlled_by(ControllerFilter::TargetPlayer(0)),
                    ),
                    position: LibraryPosition::Shuffled,
                },
            ]),
        )
        .with_text("−12: Target opponent chooses a permanent they control and returns it to its owner's hand. Then they shuffle each nonland permanent they control into its owner's library."),
    )
}
