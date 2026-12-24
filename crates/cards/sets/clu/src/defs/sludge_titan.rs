use crate::ids::SLUDGE_TITAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Together};

// Sludge Titan: Trample
// Whenever this creature enters or attacks, mill five cards. You may put a creature card and/or a land card from among them into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SLUDGE_TITAN, "Sludge Titan", "{4}{B/G}{B/G}", &["Zombie", "Giant"], 6, 6)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(5),
                    }
                    .named("milled"),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Those(Objects::named("milled")),
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .any_type(&[CardType::Creature, CardType::Land]),
                        min: 0,
                        max: 2,
                        destination: CardDestination::Hand,
                        rest: RestDestination::Stay,
                        // "a creature card and/or a land card": at most one
                        // of each.
                        together: vec![Together::EachMatchesADifferent(vec![
                            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
                            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
                        ])],
                    },
                ]),
            )
            .with_text("Whenever this creature enters or attacks, mill five cards. You may put a creature card and/or a land card from among them into your hand."),
        )
}
