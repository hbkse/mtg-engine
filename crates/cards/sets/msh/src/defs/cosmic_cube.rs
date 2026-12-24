use crate::ids::COSMIC_CUBE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Cosmic Cube: Ward {2}
// Whenever you attack, look at the top six cards of your library. You may cast a spell from among them with mana value less than or equal to the greatest power among attacking creatures you control without paying its mana cost. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let greatest_attacking_power = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().you_control().attacking()),
        what: Aggregate::GreatestPower,
    };
    CardDefinition::artifact(COSMIC_CUBE, "Cosmic Cube", "{5}")
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![],
                Effect::seq(vec![
                    // Look at the top six; they stay on top until one is
                    // cast (rule 608.2g).
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(6),
                        filter: ObjectFilter::in_zone(FilterZone::Library),
                        min: u32::MAX,
                        max: u32::MAX,
                        destination: CardDestination::Stay,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                    Effect::CastIfAble {
less: 0,
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        // Rules 601.3 / 716.3 / 709.3 / 712.9: the mana
                        // value of the spell as cast, not of the card.
                        spell_max_mana_value: Some(greatest_attacking_power),
                        spells: None,
                        what: Objects::TopOfLibrary {
                            of: PlayerRef::Controller,
                            count: Box::new(Amount::Fixed(6)),
                        },
                        player: PlayerRef::Controller,
                        free: true,
                        optional: true,
                        exiled_instead_of_graveyard: false,
                        cost: None,
                    }.named("cast"),
                    // The rest: six, less the one cast.
                    Effect::PutIntoLibrary {
                        what: Objects::TopOfLibrary {
                            of: PlayerRef::Controller,
                            count: Box::new(Amount::Minus(
                                Box::new(Amount::Fixed(6)),
                                Box::new(Amount::named("cast")),
                            )),
                        },
                        position: LibraryPosition::BottomInRandomOrder,
                    },
                ]),
            )
            .with_text("Whenever you attack, look at the top six cards of your library. You may cast a spell from among them with mana value less than or equal to the greatest power among attacking creatures you control without paying its mana cost. Put the rest on the bottom of your library in a random order."),
        )
}
