use crate::helpers::{mana, mana_ability, put_counters, you_control_one};
use crate::ids::TRENZALORE_CLOCKTOWER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Trenzalore Clocktower: {T}: Add {U}. Put a time counter on Trenzalore Clocktower.
// {1}{U}, {T}, Remove twelve time counters from Trenzalore Clocktower and exile it: Shuffle your graveyard and hand into your library, then draw seven cards. Activate only if you control a Time Lord.
pub fn card() -> CardDefinition {
    CardDefinition::land(TRENZALORE_CLOCKTOWER, "Trenzalore Clocktower")
        .legendary()
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::seq(vec![
                Effect::add_mana(ManaType::Blue),
                put_counters(Objects::This, CounterKind::time(), 1),
            ]),
        ))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(you_control_one(
                    ObjectFilter::permanent().subtype("Time Lord").you_control(),
                )),
                ..ActivatedAbility::new(
                    vec![
                        mana("{1}{U}"),
                        Cost::Tap,
                        Cost::RemoveCounters {
                            counter: CounterKind::time(),
                            count: 12,
                        },
                        Cost::ExileThis,
                    ],
                    vec![],
                    Effect::seq(vec![
                        Effect::PutIntoLibrary {
                            what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(
                                vec![
                                    ObjectFilter::card_in_graveyard().you_own(),
                                    ObjectFilter::card_in_hand().you_own(),
                                ],
                            )),
                            position: LibraryPosition::Shuffled,
                        },
                        Effect::draw(7),
                    ]),
                )
            })
            .with_text("{1}{U}, {T}, Remove twelve time counters from Trenzalore Clocktower and exile it: Shuffle your graveyard and hand into your library, then draw seven cards. Activate only if you control a Time Lord."),
        )
}
