use crate::helpers::*;
use crate::ids::AND_THEY_SHALL_KNOW_NO_FEAR;
use mtg_engine_core::ability::Keyword::Indestructible;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{Predicate, SourceRelation};

// And They Shall Know No Fear: Choose a creature type. Creatures you control of the chosen type get +1/+0 and gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        AND_THEY_SHALL_KNOW_NO_FEAR,
        "And They Shall Know No Fear",
        "{1}{W}",
    )
    .spell(vec![], {
        let chosen = || {
            Objects::Matching(
                creatures_you_control().with(Predicate::Source(SourceRelation::ChosenType)),
            )
        };
        Effect::seq(vec![
            Effect::ChooseCreatureType,
            Effect::Pump {
                what: chosen(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
            Effect::gain_keyword(chosen(), Indestructible),
        ])
    })
}
