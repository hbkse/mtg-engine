use crate::ids::CAUGHT_RED_HANDED;
use mtg_engine_core::ability::{Ability, Keyword::Haste, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Caught Red-Handed: This spell can't be countered. (This includes by the ward ability.)
// Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. Suspect it. (It has menace and can't block.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CAUGHT_RED_HANDED, "Caught Red-Handed", "{4}{R}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Haste),
                Effect::suspect(Objects::Target(0)),
            ]),
        )
}
