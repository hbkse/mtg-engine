use crate::helpers::*;
use crate::ids::LEAF_CROWNED_ELDER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Leaf-Crowned Elder: Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, you may play that card without paying its mana cost.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        LEAF_CROWNED_ELDER,
        "Leaf-Crowned Elder",
        "{2}{G}{G}",
        &["Treefolk", "Shaman"],
        3,
        5,
    )
    .with_ability(kinship(
        // Rules 305.1 / 601.2: a land is played, anything else cast; played
        // from the library as part of this resolution, X = 0.
        Effect::if_else(
            Condition::Matches {
                what: top(),
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
            },
            Effect::Optional {
                effect: Box::new(Effect::PlayLand(top())),
            },
            Effect::CastIfAble {
less: 0,
                any_mana: false,
                transformed: false,
                face_down: false,
                spell_max_mana_value: None,
                spells: None,
                what: top(),
                player: PlayerRef::Controller,
                free: true,
                optional: true,
                exiled_instead_of_graveyard: false,
                cost: None,
            },
        ),
        "Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, you may play that card without paying its mana cost.",
    ))
}
