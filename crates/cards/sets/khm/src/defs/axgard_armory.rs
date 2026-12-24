use crate::helpers::*;
use crate::ids::AXGARD_ARMORY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::ManaType::White;
use mtg_engine_core::target::ObjectFilter;

// Axgard Armory: This land enters tapped.
// {T}: Add {W}.
// {1}{R}{R}{W}, {T}, Sacrifice this land: Search your library for an Aura card and/or an Equipment card, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(AXGARD_ARMORY, "Axgard Armory")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(White))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}{R}{W}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::search_library_for_each(
                    vec![
                        ObjectFilter::card_in_library().subtype("Aura"),
                        ObjectFilter::card_in_library().subtype("Equipment"),
                    ],
                    CardDestination::Hand,
                ),
            )
            .with_text("{1}{R}{R}{W}, {T}, Sacrifice this land: Search your library for an Aura card and/or an Equipment card, reveal them, put them into your hand, then shuffle."),
        )
}
