use crate::helpers::*;
use crate::ids::SLAVE_OF_BOLAS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Slave of Bolas: Gain control of target creature. Untap that creature. It gains haste until end of turn. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SLAVE_OF_BOLAS, "Slave of Bolas", "{3}{U/R}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            at_next_end_step(Effect::sacrifice(Objects::Target(0))),
        ]),
    )
}
