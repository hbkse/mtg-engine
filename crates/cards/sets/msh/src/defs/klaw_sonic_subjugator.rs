use crate::ids::KLAW_SONIC_SUBJUGATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Klaw, Sonic Subjugator: Sonic Attack — When Klaw enters, target player reveals a number of cards from their hand equal to one plus the number of creature cards in your graveyard. You choose one of them. That player discards that card.
pub fn card() -> CardDefinition {
    let creature_cards = Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .owned_by(ControllerFilter::You),
        ),
        what: Aggregate::Count,
    };
    let their_hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::creature(
        KLAW_SONIC_SUBJUGATOR,
        "Klaw, Sonic Subjugator",
        "{2}{B}",
        &["Human", "Rogue", "Villain"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::seq(vec![
                // Rule 608.2d: that player picks the cards they reveal, the
                // number computed now.
                Effect::ChooseObjects {
                    chooser: PlayerRef::Target(0),
                    filter: their_hand(),
                    count: Amount::Plus(Box::new(creature_cards), 1),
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
        .with_text("Sonic Attack — When Klaw enters, target player reveals a number of cards from their hand equal to one plus the number of creature cards in your graveyard. You choose one of them. That player discards that card."),
    )
}
