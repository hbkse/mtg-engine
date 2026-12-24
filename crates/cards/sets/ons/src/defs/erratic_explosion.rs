use crate::helpers::*;
use crate::ids::ERRATIC_EXPLOSION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Erratic Explosion: Choose any target. Reveal cards from the top of your library until you reveal a nonland card. Erratic Explosion deals damage equal to that card's mana value to that permanent or player. Put the revealed cards on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ERRATIC_EXPLOSION, "Erratic Explosion", "{2}{R}").spell(
        vec![TargetSpec::any_target()],
        reveal_until_nonland(|amount| Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount,
        }),
    )
}
