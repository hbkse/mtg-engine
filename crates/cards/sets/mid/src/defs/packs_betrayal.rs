use crate::helpers::*;
use crate::ids::PACKS_BETRAYAL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Pack's Betrayal: Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. If you control a Wolf or Werewolf, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PACKS_BETRAYAL, "Pack's Betrayal", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            Effect::when(
                you_control_one(
                    ObjectFilter::permanent()
                        .with(Predicate::Subtype(strings(&["Wolf", "Werewolf"])))
                        .you_control(),
                ),
                Effect::scry(2),
            ),
        ]),
    )
}
