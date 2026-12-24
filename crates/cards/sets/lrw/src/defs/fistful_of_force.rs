use crate::ids::FISTFUL_OF_FORCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fistful of Force: Target creature gets +2/+2 until end of turn. Clash with an opponent. If you win, that creature gets an additional +2/+2 and gains trample until end of turn. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FISTFUL_OF_FORCE, "Fistful of Force", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::clash(),
            Effect::when(
                Condition::won_clash(),
                Effect::seq(vec![
                    Effect::pump(0, 2, 2),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                ]),
            ),
        ]),
    )
}
