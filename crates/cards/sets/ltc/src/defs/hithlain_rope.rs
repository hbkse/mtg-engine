use crate::helpers::*;
use crate::ids::HITHLAIN_ROPE;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Hithlain Rope: This artifact can't be sacrificed.
// {1}, {T}: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. The player to your right gains control of this artifact.
// {2}, {T}: Draw a card. The player to your right gains control of this artifact.
pub fn card() -> CardDefinition {
    // In a two-player game, the player to your right is your opponent.
    let passes = || Effect::GainControl {
        what: Objects::This,
        player: PlayerRef::EachOpponent,
        until_end_of_turn: false,
    };
    CardDefinition::artifact(HITHLAIN_ROPE, "Hithlain Rope", "{2}")
        // Rules 701.21a / 101.2.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeSacrificed,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    search_basic_lands(1, CardDestination::BattlefieldTapped),
                    passes(),
                ]),
            )
            .with_text("{1}, {T}: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. The player to your right gains control of this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                Effect::seq(vec![Effect::draw(1), passes()]),
            )
            .with_text("{2}, {T}: Draw a card. The player to your right gains control of this artifact."),
        )
}
