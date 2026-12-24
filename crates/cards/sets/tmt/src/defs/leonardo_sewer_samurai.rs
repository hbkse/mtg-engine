use crate::helpers::*;
use crate::ids::LEONARDO_SEWER_SAMURAI;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Leonardo, Sewer Samurai: Sneak {2}{W}{W}
// Double strike
// During your turn, you may cast creature spells with power or toughness 1 or less from your graveyard. If you cast a spell this way, that creature enters with a finality counter on it. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        LEONARDO_SEWER_SAMURAI,
        "Leonardo, Sewer Samurai",
        "{3}{W}",
        &["Mutant", "Ninja", "Turtle", "Samurai"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::sneak("{2}{W}{W}"))
    .with_keywords(&[DoubleStrike])
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        life_for_mana_value: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_control()
            .with_type(CardType::Creature)
            .any_of(vec![any().max_power(1), any().max_toughness(1)]),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: Some(Condition::YourTurn),
        additional_costs: vec![],
    }))
    // Rule 122.1h: the finality counter, put on as the creature enters.
    .with_ability(Ability::Static(StaticAbility::GrantToPlayedThisWay(
        Box::new(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("finality"),
            count: 1.into(),
            condition: None,
        })),
    )))
}
