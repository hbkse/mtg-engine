use crate::helpers::*;
use crate::ids::FINALE_OF_DEVASTATION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Finale of Devastation: Search your library and/or graveyard for a creature card with mana value X or less and put it onto the battlefield. If you search your library this way, shuffle. If X is 10 or more, creatures you control get +X/+X and gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FINALE_OF_DEVASTATION, "Finale of Devastation", "{X}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 608.2d, 701.23a: the library, the graveyard or both; only a
            // library searched is shuffled.
            Effect::search_and_or(vec![CardSource::Library, CardSource::Graveyard], |from| {
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from,
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .with_type(CardType::Creature)
                        .max_mana_value_amount(Amount::X),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                }
            }),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 10,
                },
                Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::Matching(creatures_you_control()),
                        power: Amount::X,
                        toughness: Amount::X,
                    },
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control()),
                        Keyword::Haste,
                    ),
                ]),
            ),
        ]),
    )
}
