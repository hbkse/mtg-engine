use crate::helpers::*;
use crate::ids::ESIKA_GOD_OF_THE_TREE_THE_PRISMATIC_BRIDGE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Esika, God of the Tree: Vigilance
// {T}: Add one mana of any color.
// Other legendary creatures you control have vigilance and "{T}: Add one mana of any color."
// // The Prismatic Bridge: At the beginning of your upkeep, reveal cards from the top of your library until you reveal a creature or planeswalker card. Put that card onto the battlefield and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let other_legends = || {
        ObjectFilter::creature()
            .supertype(Supertype::Legendary)
            .you_control()
            .other()
    };
    CardDefinition::creature(
        ESIKA_GOD_OF_THE_TREE_THE_PRISMATIC_BRIDGE,
        "Esika, God of the Tree",
        "{1}{G}{G}",
        &["God"],
        1,
        4,
    )
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
    .with_ability(Ability::grant(other_legends(), Vigilance))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: other_legends(),
        ability: Box::new(Ability::tap_for_mana_of_choice(&all_colors())),
    }))
    .with_modal_back_face(
        CardDefinition::enchantment(
            ESIKA_GOD_OF_THE_TREE_THE_PRISMATIC_BRIDGE,
            "The Prismatic Bridge",
            "{W}{U}{B}{R}{G}",
        )
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library()
                        .any_type(&[CardType::Creature, CardType::Planeswalker]),
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    count: None,
                    choose: None,
                },
            )
            .with_text("At the beginning of your upkeep, reveal cards from the top of your library until you reveal a creature or planeswalker card. Put that card onto the battlefield and the rest on the bottom of your library in a random order."),
        ),
    )
}
