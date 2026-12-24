use crate::ids::CORAM_THE_UNDERTAKER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter};

// Coram, the Undertaker: Coram gets +X/+0, where X is the greatest power among creature cards in all graveyards.
// Whenever Coram attacks, each player mills a card.
// During each of your turns, you may play a land and cast a spell from among cards in graveyards that were put there from libraries this turn.
pub fn card() -> CardDefinition {
    let put_there_from_libraries_this_turn = || {
        ObjectFilter::card_in_graveyard().events_this_turn(
            EventFilter::new(EventKind::ZoneChange)
                .from(FilterZone::Library)
                .to(FilterZone::Graveyard),
            EventRole::Object,
        )
    };
    CardDefinition::creature(
        CORAM_THE_UNDERTAKER,
        "Coram, the Undertaker",
        "{1}{B}{R}{G}",
        &["Human", "Warrior"],
        0,
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        // Rule 107.1b: a negative X is 0.
        power: Amount::at_least_zero(Amount::Aggregate {
            over: Objects::Matching(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            ),
            what: Aggregate::GreatestPower,
        }),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever Coram attacks, each player mills a card."),
    )
    // Rule 601.3: one land and one spell each turn, neither using up the
    // other: `once_per_type` counts the land (a land that's also an
    // artifact is still the land), `PermissionUnusedThisTurn` the spell.
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        filter: put_there_from_libraries_this_turn().with_type(CardType::Land),
        cast_only: false,
        free: false,
        once_per_type: true,
        condition: Some(Condition::YourTurn),
        additional_costs: vec![],
        life_for_mana_value: false,
        exiled_instead_of_graveyard: false,
    }))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        filter: put_there_from_libraries_this_turn(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::PermissionUnusedThisTurn,
        ])),
        additional_costs: vec![],
        life_for_mana_value: false,
        exiled_instead_of_graveyard: false,
    }))
}
