use crate::ids::UNWILLING_RECRUIT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Unwilling Recruit: Gain control of target creature until end of turn. Untap that creature. It gets +X/+0 and gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNWILLING_RECRUIT, "Unwilling Recruit", "{X}{R}{R}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::X,
                toughness: Amount::Fixed(0),
            },
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        ]),
    )
}
