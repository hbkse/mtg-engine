use crate::ids::SUNBIRDS_INVOCATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sunbird's Invocation: Whenever you cast a spell from your hand, reveal the top X cards of your library, where X is that spell's mana value. You may cast a spell with mana value X or less from among cards revealed this way without paying its mana cost. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SUNBIRDS_INVOCATION, "Sunbird's Invocation", "{5}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().cast_from_hand()),
                vec![],
                Effect::seq(vec![
                    Effect::SetX(Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ManaValue,
                    }),
                    Effect::Reveal(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::X),
                    }),
                    // Among the revealed cards, those that could be cast as
                    // a spell with mana value X or less (601.3, 716.3: the
                    // spell's, not the card's).
                    Effect::CastIfAble {
less: 0,
                        what: Objects::TopOfLibrary {
                            of: PlayerRef::Controller,
                            count: Box::new(Amount::X),
                        },
                        player: PlayerRef::Controller,
                        free: true,
                        optional: true,
                        exiled_instead_of_graveyard: false,
                        cost: None,
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        spell_max_mana_value: Some(Amount::X),
                        spells: None,
                    }.named("cast"),
                    // "The rest": the revealed cards still on top (the one
                    // cast, if any, left the library).
                    Effect::PutIntoLibrary {
                        what: Objects::TopOfLibrary {
                            of: PlayerRef::Controller,
                            count: Box::new(Amount::Minus(
                                Box::new(Amount::X),
                                Box::new(Amount::named("cast")),
                            )),
                        },
                        position: LibraryPosition::BottomInRandomOrder,
                    },
                ]),
            )
            .with_text("Whenever you cast a spell from your hand, reveal the top X cards of your library, where X is that spell's mana value. You may cast a spell with mana value X or less from among cards revealed this way without paying its mana cost. Put the rest on the bottom of your library in a random order."),
        )
}
