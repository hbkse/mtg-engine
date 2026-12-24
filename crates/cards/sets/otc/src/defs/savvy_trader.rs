use crate::helpers::*;
use crate::ids::SAVVY_TRADER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayUntil};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Savvy Trader: When this creature enters, exile target permanent card from your graveyard. You may play that card for as long as it remains exiled.
// Spells you cast from anywhere other than your hand cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAVVY_TRADER,
        "Savvy Trader",
        "{3}{G}",
        &["Human", "Citizen"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard).you_own(),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("When this creature enters, exile target permanent card from your graveyard. You may play that card for as long as it remains exiled."),
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::in_zone(FilterZone::Any).not_cast_from_hand(),
        amount: 1,
        per: None,
    }))
}
