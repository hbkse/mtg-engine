use crate::helpers::*;
use crate::ids::OVERTAKER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Overtaker: {3}{U}, {T}, Discard a card: Untap target creature and gain control of it until end of turn. That creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OVERTAKER, "Overtaker", "{1}{U}", &["Merfolk", "Spellshaper"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{3}{U}"), Cost::Tap, Cost::DiscardCard],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::Untap(Objects::Target(0)),
                    Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    },
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                ]),
            )
            .with_text("{3}{U}, {T}, Discard a card: Untap target creature and gain control of it until end of turn. That creature gains haste until end of turn."),
        )
}
