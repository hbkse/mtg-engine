use crate::helpers::*;
use crate::ids::MYRIAD_LANDSCAPE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Myriad Landscape: This land enters tapped.
// {T}: Add {C}.
// {2}, {T}, Sacrifice this land: Search your library for up to two basic land cards that share a land type, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(MYRIAD_LANDSCAPE, "Myriad Landscape")
    .with_ability(Ability::enters_tapped())
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::basic_land_card_in_library(),
                max: Amount::Fixed(2),
                // Ruling: one card alone may be found.
                together: vec![Together::Share(SharedQuality::LandType)],
                destination: CardDestination::BattlefieldTapped,
            },
        )
        .with_text("{2}, {T}, Sacrifice this land: Search your library for up to two basic land cards that share a land type, put them onto the battlefield tapped, then shuffle."),
    )
}
