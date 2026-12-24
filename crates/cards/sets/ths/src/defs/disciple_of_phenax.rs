use crate::ids::DISCIPLE_OF_PHENAX;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Disciple of Phenax: When this creature enters, target player reveals a number of cards from their hand equal to your devotion to black. You choose one of them. That player discards that card. (Each {B} in the mana costs of permanents you control counts toward your devotion to black.)
pub fn card() -> CardDefinition {
    let their_hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::creature(
        DISCIPLE_OF_PHENAX,
        "Disciple of Phenax",
        "{2}{B}{B}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::seq(vec![
                // Rule 608.2d: that player picks the cards they reveal.
                Effect::ChooseObjects {
                    chooser: PlayerRef::Target(0),
                    filter: their_hand(),
                    count: Amount::Devotion(vec![Color::Black]),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }.named("chosen"),
                Effect::choose_objects(
                    PlayerRef::Controller,
                    their_hand().among(Objects::named("chosen")),
                    1,
                ).named("picked"),
                Effect::DiscardObjects(Objects::named("picked")),
            ]),
        )
        .with_text("When this creature enters, target player reveals a number of cards from their hand equal to your devotion to black. You choose one of them. That player discards that card."),
    )
}
