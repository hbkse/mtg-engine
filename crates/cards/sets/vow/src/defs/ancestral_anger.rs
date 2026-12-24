use crate::ids::ANCESTRAL_ANGER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ancestral Anger: Target creature gains trample and gets +X/+0 until end of turn, where X is 1 plus the number of cards named Ancestral Anger in your graveyard.
// Draw a card.
pub fn card() -> CardDefinition {
    let count = |filter: ObjectFilter| Amount::Aggregate {
        over: Objects::Matching(filter),
        what: Aggregate::Count,
    };
    CardDefinition::sorcery(ANCESTRAL_ANGER, "Ancestral Anger", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Trample),
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Plus(
                    Box::new(count(
                        ObjectFilter::card_in_graveyard()
                            .you_control()
                            .named("Ancestral Anger"),
                    )),
                    1,
                ),
                toughness: Amount::Fixed(0),
            },
            Effect::draw(1),
        ]),
    )
}
