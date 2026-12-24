use crate::helpers::*;
use crate::ids::DROMOKAS_COMMAND;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, DamageShield, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Dromoka's Command: Choose two —
// • Prevent all damage target instant or sorcery spell would deal this turn.
// • Target player sacrifices an enchantment of their choice.
// • Put a +1/+1 counter on target creature.
// • Target creature you control fights target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DROMOKAS_COMMAND, "Dromoka's Command", "{G}{W}").modal_choose(
        2,
        false,
        vec![
            (
                vec![TargetSpec::object(instant_or_sorcery_spell())],
                DamageShield::dealt_by(Objects::Target(0)).effect(),
            ),
            (
                vec![TargetSpec::player()],
                Effect::PlayerSacrifices {
                    player: PlayerRef::Target(0),
                    filter: ObjectFilter::permanent().with_type(CardType::Enchantment),
                    count: Amount::Fixed(1),
                },
            ),
            (
                vec![TargetSpec::creature()],
                plus_one_counter(Objects::Target(0)),
            ),
            (
                vec![
                    TargetSpec::creature().you_control(),
                    TargetSpec::object(opponents_creature()),
                ],
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            ),
        ],
    )
}
