use crate::ids::ONCE_UPON_A_TIME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Once Upon a Time: If this spell is the first spell you've cast this game, you may cast it without paying its mana cost.
// Look at the top five cards of your library. You may reveal a creature or land card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ONCE_UPON_A_TIME, "Once Upon a Time", "{1}{G}")
        // Rules 118.9 / 601.2i: casting it without paying its mana cost is
        // an alternative cost, judged while it's cast (it isn't counted
        // among the spells cast this game until it becomes cast).
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::parse("{0}").expect("cost"),
            condition: Some(Condition::AmountEquals {
                amount: Amount::SpellsCastThisGame(PlayerRef::Controller),
                n: 0,
            }),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library()
                    .any_type(&[CardType::Creature, CardType::Land]),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
}
