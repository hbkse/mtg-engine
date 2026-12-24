use crate::helpers::*;
use crate::ids::KEEN_EYED_CURATOR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Keen-Eyed Curator: As long as there are four or more card types among cards exiled with this creature, it gets +4/+4 and has trample.
// {1}: Exile target card from a graveyard.
pub fn card() -> CardDefinition {
    let four_types = || Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::ExiledWithThis,
            what: Aggregate::DistinctCardTypes,
        },
        n: 4,
    };
    CardDefinition::creature(
        KEEN_EYED_CURATOR,
        "Keen-Eyed Curator",
        "{G}{G}",
        &["Raccoon", "Scout"],
        3,
        3,
    )
    .with_ability(self_static(
        four_types(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(4),
            toughness: Amount::Fixed(4),
        },
    ))
    .with_ability(self_static(
        four_types(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::ExileWithSource(Objects::Target(0)),
        )
        .with_text("{1}: Exile target card from a graveyard."),
    )
}
