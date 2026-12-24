use crate::ids::GARBAGE_FIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Garbage Fire: Reveal this card as you draft it and note how many cards you've drafted this draft round, including this card.
// Garbage Fire deals damage to target creature equal to the highest number you noted for cards named Garbage Fire.
pub fn card() -> CardDefinition {
    // Our games don't begin with a draft, so the highest number noted is 0: it
    // deals no damage.
    CardDefinition::instant(GARBAGE_FIRE, "Garbage Fire", "{2}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(0, 0))
}
