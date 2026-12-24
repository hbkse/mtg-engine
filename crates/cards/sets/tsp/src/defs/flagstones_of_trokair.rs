use crate::ids::FLAGSTONES_OF_TROKAIR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Flagstones of Trokair: {T}: Add {W}.
// When Flagstones of Trokair is put into a graveyard from the battlefield, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(FLAGSTONES_OF_TROKAIR, "Flagstones of Trokair")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::search_library(
                        ObjectFilter::card_in_library().subtype("Plains"),
                        1,
                        CardDestination::BattlefieldTapped,
                    )),
                },
            )
            .with_text("When Flagstones of Trokair is put into a graveyard from the battlefield, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle."),
        )
}
