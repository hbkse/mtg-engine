use crate::helpers::*;
use crate::ids::URBORG_SCAVENGERS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Urborg Scavengers: Whenever this creature enters or attacks, exile target card from a graveyard. Put a +1/+1 counter on this creature.
// This creature has flying as long as a card exiled with it has flying. The same is true for first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, reach, trample, and vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URBORG_SCAVENGERS,
        "Urborg Scavengers",
        "{2}{B}",
        &["Spirit"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::seq(vec![
                // Rule 607.2a: exiled "with" it, for the abilities below.
                Effect::ExileWithSource(Objects::Target(0)),
                plus_one_counter(Objects::This),
            ]),
        )
        .with_text("Whenever this creature enters or attacks, exile target card from a graveyard. Put a +1/+1 counter on this creature."),
    )
    // Rules 613.1f / 702.11d: a hexproof variant ("hexproof from black") is
    // gained as it is.
    .with_ability(Ability::Static(StaticAbility::has_keyword_abilities_of(
        ObjectFilter::card_in_exile().exiled_with_source(),
        &[
            Keyword::Flying,
            Keyword::FirstStrike,
            Keyword::DoubleStrike,
            Keyword::Deathtouch,
            Keyword::Haste,
            Keyword::Hexproof,
            Keyword::Indestructible,
            Keyword::Lifelink,
            Keyword::Menace,
            Keyword::Reach,
            Keyword::Trample,
            Keyword::Vigilance,
        ],
    )))
}
