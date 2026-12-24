use crate::helpers::*;
use crate::ids::CAPRICIOUS_HELLRAISER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Capricious Hellraiser: This spell costs {3} less to cast if you have nine or more cards in your graveyard.
// Flying
// When this creature enters, exile three cards at random from your graveyard. Choose a noncreature, nonland card from among them and copy it. You may cast the copy without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPRICIOUS_HELLRAISER,
        "Capricious Hellraiser",
        "{3}{R}{R}{R}",
        &["Phyrexian", "Dragon"],
        4,
        4,
    )
    .with_ability(Ability::CostsLess {
        amount: 3,
        per: None,
        condition: Some(Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_graveyard().you_own()),
            n: 9,
        }),
    })
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::ChooseAtRandom {
                among: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                filter: ObjectFilter::card_in_graveyard(),
                count: 3,
            }.named("chosen"),
            Effect::exile(Objects::named("chosen")).named("exiled"),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::card_in_exile()
                    .not_type(CardType::Creature)
                    .not_type(CardType::Land)
                    .among(Objects::named("exiled")),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }.named("picked"),
            Effect::cast_copy_of(Objects::named("picked"), true),
        ]))
        .with_text("When this creature enters, exile three cards at random from your graveyard. Choose a noncreature, nonland card from among them and copy it. You may cast the copy without paying its mana cost."),
    )
}
