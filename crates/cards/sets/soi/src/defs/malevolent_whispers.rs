use crate::ids::MALEVOLENT_WHISPERS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Malevolent Whispers: Gain control of target creature until end of turn. Untap that creature. It gets +2/+0 and gains haste until end of turn.
// Madness {3}{R} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MALEVOLENT_WHISPERS, "Malevolent Whispers", "{3}{R}")
        .with_ability(Ability::madness("{3}{R}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Target(0)),
                Effect::pump(0, 2, 0),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        )
}
