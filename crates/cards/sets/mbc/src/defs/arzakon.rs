use crate::helpers::*;
use crate::ids::{ARZAKON, BLACK_LOTUS};
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Arzakon: +2: Arzakon deals 3 damage to any other target.
// −3: Create a Black Lotus token. (It's a {0} artifact with "{T}, Sacrifice this token: Add three mana of any one color.")
// −7: Each player shuffles their hand and graveyard into their library, then draws seven cards.
// Arzakon can be your commander.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(ARZAKON, "Arzakon", "{W}{U}{B}{R}{G}", "Arzakon", 4)
        .legendary()
        .with_ability(
            Ability::loyalty(
                2,
                vec![TargetSpec::any_other_target(ObjectFilter::attached_self())],
                Effect::damage(3, 0),
            )
            .with_text("+2: Arzakon deals 3 damage to any other target."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![],
                Effect::CreateNamedToken {
                    player: PlayerRef::Controller,
                    card: BLACK_LOTUS,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("−3: Create a Black Lotus token."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![],
                Effect::seq(vec![
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachPlayer,
                        effect: Box::new(Effect::PutIntoLibrary {
                            what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                                ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
                                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
                            ])),
                            position: LibraryPosition::Shuffled,
                        }),
                    },
                    Effect::DrawCards {
                        player: PlayerRef::EachPlayer,
                        count: Amount::Fixed(7),
                    },
                ]),
            )
            .with_text("−7: Each player shuffles their hand and graveyard into their library, then draws seven cards."),
        )
}
