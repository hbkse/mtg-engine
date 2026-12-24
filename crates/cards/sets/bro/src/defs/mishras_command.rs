use crate::helpers::*;
use crate::ids::MISHRAS_COMMAND;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Mishra's Command: Choose two —
// • Choose target player. They may discard up to X cards. Then they draw a card for each card discarded this way.
// • This spell deals X damage to target creature.
// • This spell deals X damage to target planeswalker.
// • Target creature gets +X/+0 and gains haste until end of turn.
pub fn card() -> CardDefinition {
    let x_damage = || Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Target(0),
        amount: Amount::X,
    };
    CardDefinition::sorcery(MISHRAS_COMMAND, "Mishra's Command", "{X}{R}").modal_choose(
        2,
        false,
        vec![
            (
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    // Rule 701.9b: the target player chooses from none to X.
                    Effect::DiscardAnyNumber {
                        player: PlayerRef::Target(0),
                        max: Some(Amount::X),
                    }
                    .named("discarded"),
                    Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::named("discarded"),
                    },
                ]),
            ),
            (vec![TargetSpec::creature()], x_damage()),
            (vec![TargetSpec::object(planeswalker())], x_damage()),
            (
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::Target(0),
                        power: Amount::X,
                        toughness: Amount::Fixed(0),
                    },
                    Effect::gain_keyword(Objects::Target(0), Haste),
                ]),
            ),
        ],
    )
}
