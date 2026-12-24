use crate::helpers::*;
use crate::ids::TEFERI_TEMPORAL_ARCHMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Teferi, Temporal Archmage: +1: Look at the top two cards of your library. Put one of them into your hand and the other on the bottom of your library.
// −1: Untap up to four target permanents.
// −10: You get an emblem with "You may activate loyalty abilities of planeswalkers you control on any player's turn any time you could cast an instant."
// Teferi, Temporal Archmage can be your commander.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(TEFERI_TEMPORAL_ARCHMAGE, "Teferi, Temporal Archmage", "{4}{U}{U}", "Teferi", 5)
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(2),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        )
        .with_text("+1: Look at the top two cards of your library. Put one of them into your hand and the other on the bottom of your library."),
    )
    .with_ability(
        Ability::loyalty(
            -1,
            vec![TargetSpec::permanent().up_to(Amount::Fixed(4))],
            Effect::Untap(Objects::EachTarget),
        )
        .with_text("−1: Untap up to four target permanents."),
    )
    .with_ability(
        Ability::loyalty(
            -10,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::Static(
                    StaticAbility::LoyaltyAbilitiesAtInstantSpeed {
                        filter: planeswalkers_you_control(),
                    },
                )],
            },
        )
        .with_text("−10: You get an emblem with \"You may activate loyalty abilities of planeswalkers you control on any player's turn any time you could cast an instant.\""),
    )
}
