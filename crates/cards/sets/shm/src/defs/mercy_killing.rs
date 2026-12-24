use crate::helpers::*;
use crate::ids::MERCY_KILLING;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mercy Killing: Target creature's controller sacrifices it, then creates X 1/1 green and white Elf Warrior creature tokens, where X is that creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MERCY_KILLING, "Mercy Killing", "{2}{G/W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Rule 608.2h: its power as it is before it's sacrificed.
            Effect::SetX(Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            }),
            Effect::its_controller_sacrifices(Objects::Target(0)),
            Effect::create_tokens_for(
                PlayerRef::ControllerOfTarget(0),
                token("shm", token_ids::ELF_WARRIOR_1_1_WHITE_GREEN),
                Amount::X,
            ),
        ]),
    )
}
