use crate::helpers::*;
use crate::ids::CAPTIVATING_CREW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Captivating Crew: {3}{R}: Gain control of target creature an opponent controls until end of turn. Untap that creature. It gains haste until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTIVATING_CREW,
        "Captivating Crew",
        "{3}{R}",
        &["Human", "Pirate"],
        4,
        3,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{3}{R}")],
            vec![TargetSpec::object(opponents_creature())],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        )
        .with_text("{3}{R}: Gain control of target creature an opponent controls until end of turn. Untap that creature. It gains haste until end of turn. Activate only as a sorcery."),
    )
}
