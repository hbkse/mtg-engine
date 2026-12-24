use crate::helpers::*;
use crate::ids::DEATHKNELL_KAMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Deathknell Kami: Flying
// {2}: This creature gets +1/+1 until end of turn. Sacrifice it at the beginning of the next end step.
// Soulshift 1 (When this creature dies, you may return target Spirit card with mana value 1 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEATHKNELL_KAMI, "Deathknell Kami", "{1}{B}", &["Spirit"], 0, 1)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::soulshift(1))
.with_ability(Ability::activated(vec![mana("{2}")], vec![], Effect::seq(vec![Effect::pump_self(1, 1), at_next_end_step(Effect::sacrifice(Objects::This))])).with_text("{2}: This creature gets +1/+1 until end of turn. Sacrifice it at the beginning of the next end step."))
}
