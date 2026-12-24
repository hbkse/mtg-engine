use crate::helpers::*;
use crate::ids::ASSASSIN_DEN;
use mtg_engine_core::ability::{Ability, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Assassin Den: Defender (This creature can't attack.)
// {3}{U}: Put a +1/+1 counter on target creature you control. It can't be blocked this turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ASSASSIN_DEN, "Assassin Den", "{3}{U}", &["Wall"], 2, 4)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{3}{U}")],
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    plus_counter(0),
                    Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                ]),
            )
            .with_text("{3}{U}: Put a +1/+1 counter on target creature you control. It can't be blocked this turn. Activate only as a sorcery."),
        )
}
