use crate::helpers::*;
use crate::ids::ONCE_AND_FUTURE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Once and Future: Return target card from your graveyard to your hand. Put up to one other target card from your graveyard on top of your library. Exile Once and Future.
// Adamant — If at least three green mana was spent to cast this spell, instead return those cards to your hand and exile Once and Future.
pub fn card() -> CardDefinition {
    let mine = || ObjectFilter::card_in_graveyard().you_control();
    CardDefinition::instant(ONCE_AND_FUTURE, "Once and Future", "{3}{G}").spell(
        vec![
            TargetSpec::object(mine()),
            TargetSpec::object(mine().other_than_target(0)).optional(),
        ],
        Effect::seq(vec![
            Effect::if_else(
                adamant(ManaType::Green),
                Effect::ReturnToHand(Objects::EachTarget),
                Effect::seq(vec![
                    Effect::ReturnToHand(Objects::Target(0)),
                    Effect::PutIntoLibrary {
                        what: Objects::Target(1),
                        position: LibraryPosition::Top,
                    },
                ]),
            ),
            Effect::exile(Objects::This),
        ]),
    )
}
