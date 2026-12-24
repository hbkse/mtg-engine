use crate::helpers::*;
use crate::ids::METATHRAN_AEROSTAT;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Metathran Aerostat: Flying
// {X}{U}: You may put a creature card with mana value X from your hand onto the battlefield. If you do, return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(METATHRAN_AEROSTAT, "Metathran Aerostat", "{2}{U}{U}", &["Metathran"], 2, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{X}{U}")],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand()
                            .with_type(CardType::Creature)
                            .mana_value_amount(Amount::X),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("taken"),
                            n: 1,
                        },
                        Effect::ReturnToHand(Objects::This),
                    ),
                ]),
            )
            .with_text("{X}{U}: You may put a creature card with mana value X from your hand onto the battlefield. If you do, return this creature to its owner's hand."),
        )
}
