use crate::helpers::*;
use crate::ids::AVENGERS_TOWER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, ManaProduce, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Avengers Tower: {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast a Hero spell or to activate an ability of a Hero source.
// {4}, {T}: Look at the top three cards of your library. You may reveal a Hero card from among them and put it into your hand. Put the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::land(AVENGERS_TOWER, "Avengers Tower")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().subtype("Hero")),
                abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any).subtype("Hero")),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(3),
                        filter: ObjectFilter::card_in_library().subtype("Hero"),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    Effect::PutIntoLibrary {
                        what: Objects::TopOfLibrary {
                            of: PlayerRef::Controller,
                            count: Box::new(Amount::Minus(
                                Box::new(Amount::Fixed(3)),
                                Box::new(Amount::named("taken")),
                            )),
                        },
                        position: LibraryPosition::BottomInAnyOrder,
                    },
                ]),
            )
            .with_text("{4}, {T}: Look at the top three cards of your library. You may reveal a Hero card from among them and put it into your hand. Put the rest on the bottom of your library in any order."),
        )
}
