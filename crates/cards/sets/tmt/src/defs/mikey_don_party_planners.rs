use crate::ids::MIKEY_DON_PARTY_PLANNERS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Mikey & Don, Party Planners: Ward {2}
// You may look at the top card of your library any time.
// You may play lands and cast Mutant, Ninja, or Turtle spells from the top of your library. If you cast a creature spell this way, that creature enters with an additional +1/+1 counter on it.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        MIKEY_DON_PARTY_PLANNERS,
        "Mikey & Don, Party Planners",
        "{2}{G/U}{G/U}",
        &["Mutant", "Ninja", "Turtle"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .top_of_library()
            .any_of(vec![
                any().with_type(CardType::Land),
                any().with(Predicate::Subtype(vec![
                    "Mutant".into(),
                    "Ninja".into(),
                    "Turtle".into(),
                ])),
            ]),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    // Rule 614.1c: the additional counter, put on as the creature enters
    // (a land played this way isn't a creature, so gets none).
    .with_ability(Ability::Static(StaticAbility::GrantToPlayedThisWay(
        Box::new(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self().with_type(CardType::Creature),
            counter: CounterKind::PlusOnePlusOne,
            count: 1.into(),
            condition: None,
        })),
    )))
}
