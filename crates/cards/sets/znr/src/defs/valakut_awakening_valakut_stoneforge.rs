use crate::ids::VALAKUT_AWAKENING_VALAKUT_STONEFORGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Valakut Awakening: Put any number of cards from your hand on the bottom of your library, then draw that many cards plus one.
// // Valakut Stoneforge: This land enters tapped.
// {T}: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        VALAKUT_AWAKENING_VALAKUT_STONEFORGE,
        "Valakut Awakening",
        "{2}{R}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().you_own(),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::PutIntoLibrary {
                what: Objects::named("taken"),
                position: LibraryPosition::BottomArrangedByOwner,
            }
            .named("put away"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Plus(Box::new(Amount::named("put away")), 1),
            },
        ]),
    )
    .with_modal_back_face(
        CardDefinition::land(VALAKUT_AWAKENING_VALAKUT_STONEFORGE, "Valakut Stoneforge")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana(ManaType::Red)),
    )
}
