use crate::ids::AETHERWORKS_MARVEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aetherworks Marvel: Whenever a permanent you control is put into a graveyard, you get {E} (an energy counter).
// {T}, Pay six {E}: Look at the top six cards of your library. You may cast a spell from among them without paying its mana cost. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AETHERWORKS_MARVEL, "Aetherworks Marvel", "{4}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::permanent().you_control(),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::energy(PlayerRef::Controller, 1),
            )
            .with_text("Whenever a permanent you control is put into a graveyard, you get {E} (an energy counter)."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::PayEnergy(6)],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(6),
                        filter: ObjectFilter::in_zone(FilterZone::Any),
                        min: u32::MAX,
                        max: u32::MAX,
                        destination: CardDestination::Stay,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    // Rule 608.2g: cast while this resolves.
                    Effect::CastAnyNumber {
                        what: Objects::Matching(
                            ObjectFilter::card_in_library()
                                .among(Objects::named("taken"))
                                .not_type(CardType::Land),
                        ),
                        free: true,
                        play_lands: false,
                        spells: None,
                        max_total_mana_value: None,
                        exiled_instead_of_graveyard: false,
                        max: Some(1),
                    },
                    Effect::PutIntoLibrary {
                        what: Objects::Matching(ObjectFilter::card_in_library().among(Objects::named("taken"))),
                        position: LibraryPosition::BottomInRandomOrder,
                    },
                ]),
            )
            .with_text("{T}, Pay six {E}: Look at the top six cards of your library. You may cast a spell from among them without paying its mana cost. Put the rest on the bottom of your library in a random order."),
        )
}
