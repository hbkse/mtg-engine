use crate::helpers::*;
use crate::ids::AUGUR_OF_AUTUMN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Augur of Autumn: You may look at the top card of your library any time.
// You may play lands from the top of your library.
// Coven — As long as you control three or more creatures with different powers, you may cast creature spells from the top of your library.
pub fn card() -> CardDefinition {
    let coven = || Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(creatures_you_control()),
            what: Aggregate::DistinctPowers,
        },
        n: 3,
    };
    let top = || {
        ObjectFilter::card_in_library()
            .you_control()
            .top_of_library()
    };
    let may_play = |filter: ObjectFilter, cast_only: bool| StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter,
        cast_only,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    };
    CardDefinition::creature(
        AUGUR_OF_AUTUMN,
        "Augur of Autumn",
        "{1}{G}{G}",
        &["Human", "Druid"],
        2,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(may_play(
        top().with_type(CardType::Land),
        false,
    )))
    .with_ability(Ability::as_long_as(
        coven(),
        may_play(top().with_type(CardType::Creature), true),
    ))
}
