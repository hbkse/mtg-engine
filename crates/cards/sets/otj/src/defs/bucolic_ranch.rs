use crate::helpers::*;
use crate::ids::BUCOLIC_RANCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, LibraryPosition, ManaProduce, Objects,
    PlayerRef, RestDestination,
};
use mtg_engine_core::mana::{ManaRestriction, ManaType::Colorless};
use mtg_engine_core::target::ObjectFilter;

// Bucolic Ranch: {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast a Mount spell.
// {3}, {T}: Look at the top card of your library. If it's a Mount card, you may reveal it and put it into your hand. If you don't put it into your hand, you may put it on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::land(BUCOLIC_RANCH, "Bucolic Ranch")
        .with_subtypes(&["Desert"])
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: ANY_COLOR.to_vec(),
                count: 1,
            },
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().subtype("Mount")),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(1),
                        filter: ObjectFilter::card_in_library().subtype("Mount"),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    // Only if it wasn't put into the hand: it's still on top.
                    Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::named("taken"),
                            n: 0,
                        },
                        Effect::Optional {
                            effect: Box::new(Effect::PutIntoLibrary {
                                what: Objects::TopOfLibrary {
                                    of: PlayerRef::Controller,
                                    count: Box::new(Amount::Fixed(1)),
                                },
                                position: LibraryPosition::Bottom,
                            }),
                        },
                    ),
                ]),
            )
            .with_text("{3}, {T}: Look at the top card of your library. If it's a Mount card, you may reveal it and put it into your hand. If you don't put it into your hand, you may put it on the bottom of your library."),
        )
}
