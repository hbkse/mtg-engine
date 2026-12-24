use crate::ids::MARCH_OF_BURGEONING_LIFE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, CardDestination, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// March of Burgeoning Life: As an additional cost to cast this spell, you may exile any number of green cards from your hand. This spell costs {2} less to cast for each card exiled this way.
// Choose target creature with mana value less than X. Search your library for a creature card with the same name as that creature, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        MARCH_OF_BURGEONING_LIFE,
        "March of Burgeoning Life",
        "{X}{G}",
    )
    // Rules 601.2b / 601.2f: the cards exiled reduce the total cost.
    .with_ability(Ability::AdditionalCost(Cost::ExileAnyNumber {
        filter: ObjectFilter::card_in_hand().you_own().color(Color::Green),
        together: vec![],
    }))
    .with_ability(Ability::CostsLessBy(Amount::Scaled(
        Box::new(Amount::Aggregate {
            over: Objects::PaidForCost,
            what: Aggregate::Count,
        }),
        2,
    )))
    .spell(
        // "Less than X": X - 1 or less.
        vec![TargetSpec::object(
            ObjectFilter::creature().max_mana_value_amount(Amount::Plus(Box::new(Amount::X), -1)),
        )],
        Effect::search_library(
            ObjectFilter::card_in_library()
                .with_type(CardType::Creature)
                .same_name_as_target(0),
            1,
            CardDestination::BattlefieldTapped,
        ),
    )
}
