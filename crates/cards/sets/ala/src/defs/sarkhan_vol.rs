use crate::helpers::*;
use crate::ids::SARKHAN_VOL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Sarkhan Vol: +1: Creatures you control get +1/+1 and gain haste until end of turn.
// −2: Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn.
// −6: Create five 4/4 red Dragon creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(SARKHAN_VOL, "Sarkhan Vol", "{2}{R}{G}", "Sarkhan", 4)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::seq(vec![
                    pump_team(1, 1),
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control()),
                        Keyword::Haste,
                    ),
                ]),
            )
            .with_text("+1: Creatures you control get +1/+1 and gain haste until end of turn."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![TargetSpec::creature()],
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
            .with_text("−2: Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn."),
        )
        .with_ability(
            Ability::loyalty(
                -6,
                vec![],
                Effect::create_tokens(token("ala", token_ids::DRAGON_4_4_RED_FLYING), 5),
            )
            .with_text("−6: Create five 4/4 red Dragon creature tokens with flying."),
        )
}
