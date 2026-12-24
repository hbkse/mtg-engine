use crate::helpers::*;
use crate::ids::HEARTH_ELEMENTAL_STOKE_GENIUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Hearth Elemental: This spell costs {X} less to cast, where X is the number of cards in your graveyard that are instant cards, sorcery cards, and/or have an Adventure.
// // Stoke Genius: Discard your hand, then draw two cards. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    let counted = ObjectFilter::card_in_graveyard().you_own().any_of(vec![
        any().any_type(&[CardType::Instant, CardType::Sorcery]),
        // Rule 716.2a.
        any().with_adventure(),
    ]);
    CardDefinition::creature(
        HEARTH_ELEMENTAL_STOKE_GENIUS,
        "Hearth Elemental",
        "{5}{R}",
        &["Elemental"],
        4,
        5,
    )
    .with_ability(Ability::CostsLessBy(count(counted)))
    .with_adventure(
        CardDefinition::sorcery(HEARTH_ELEMENTAL_STOKE_GENIUS, "Stoke Genius", "{1}{R}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    },
                    Effect::draw(2),
                ]),
            ),
    )
}
