use crate::ids::GRAND_MASTER_OF_FLOWERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Grand Master of Flowers: As long as Grand Master of Flowers has seven or more loyalty counters on him, he's a 7/7 Dragon God creature with flying and indestructible.
// +1: Target creature without first strike, double strike, or vigilance can't attack or block until your next turn.
// +1: Search your library and/or graveyard for a card named Monk of the Open Hand, reveal it, and put it into your hand. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        GRAND_MASTER_OF_FLOWERS,
        "Grand Master of Flowers",
        "{2}{W}{W}",
        "Bahamut",
        3,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(CounterKind::Loyalty),
            },
            n: 7,
        },
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                // Rule 205.1a: a creature, no longer a planeswalker.
                set_types: Some(vec![CardType::Creature]),
                set_subtypes: Some(vec!["Dragon".into(), "God".into()]),
                add_abilities: vec![
                    Ability::Keyword(Keyword::Flying),
                    Ability::Keyword(Keyword::Indestructible),
                ],
                set_base_pt: Some((7, 7)),
                ..Default::default()
            },
        },
    ))
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .without_keyword(Keyword::FirstStrike)
                    .without_keyword(Keyword::DoubleStrike)
                    .without_keyword(Keyword::Vigilance),
            )],
            Effect::UntilYourNextTurn(Box::new(Effect::restrict(
                Objects::Target(0),
                Restriction::CantAttackOrBlock,
            ))),
        )
        .with_text("+1: Target creature without first strike, double strike, or vigilance can't attack or block until your next turn."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::search_and_or(vec![CardSource::Library, CardSource::Graveyard], |from| {
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from,
                    filter: ObjectFilter::in_zone(FilterZone::Any).named("Monk of the Open Hand"),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                }
            }),
        )
        .with_text("+1: Search your library and/or graveyard for a card named Monk of the Open Hand, reveal it, and put it into your hand. If you search your library this way, shuffle."),
    )
}
