use crate::ids::PORTENT_OF_CALAMITY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Together};

// Portent of Calamity: Reveal the top X cards of your library. For each card type, you may exile a card of that type from among them. Put the rest into your graveyard. You may cast a spell from among the exiled cards without paying its mana cost if you exiled four or more cards this way. Then put the rest of the exiled cards into your hand.
pub fn card() -> CardDefinition {
    let kinds: Vec<ObjectFilter> = [
        CardType::Artifact,
        CardType::Battle,
        CardType::Creature,
        CardType::Enchantment,
        CardType::Instant,
        CardType::Kindred,
        CardType::Land,
        CardType::Planeswalker,
        CardType::Sorcery,
    ]
    .into_iter()
    .map(|t| ObjectFilter::card_in_library().with_type(t))
    .collect();
    CardDefinition::sorcery(PORTENT_OF_CALAMITY, "Portent of Calamity", "{X}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::reveal_top(Amount::X),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(Amount::X),
                filter: ObjectFilter::card_in_library().any_of(kinds.clone()),
                min: 0,
                max: 9,
                destination: CardDestination::Exile,
                rest: RestDestination::Graveyard,
                // One card for each card type: no two chosen cards stand
                // for the same type (an artifact creature counts for
                // either, but only one).
                together: vec![Together::EachMatchesADifferent(kinds)],
            }
            .named("taken"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("taken"),
                    n: 4,
                },
                Effect::CastAnyNumber {
                    what: Objects::named("taken"),
                    free: true,
                    play_lands: false,
                    spells: None,
                    max_total_mana_value: None,
                    exiled_instead_of_graveyard: false,
                    max: Some(1),
                },
            ),
            Effect::ReturnToHand(Objects::named("taken")),
        ]),
    )
}
