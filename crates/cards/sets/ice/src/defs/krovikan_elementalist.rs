use crate::helpers::*;
use crate::ids::KROVIKAN_ELEMENTALIST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Krovikan Elementalist: {2}{R}: Target creature gets +1/+0 until end of turn.
// {U}{U}: Target creature you control gains flying until end of turn. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KROVIKAN_ELEMENTALIST,"Krovikan Elementalist","{B}{B}",&["Human","Wizard"],1,1)
.with_ability(Ability::activated(vec![mana("{2}{R}")], vec![TargetSpec::creature()], Effect::pump(Objects::Target(0), 1, 0)).with_text("{2}{R}: Target creature gets +1/+0 until end of turn."))
.with_ability(Ability::activated(vec![mana("{U}{U}")], vec![TargetSpec::creature().you_control()], Effect::seq(vec![Effect::gain_keyword(Objects::Target(0), Keyword::Flying), at_next_end_step(Effect::sacrifice(Objects::Target(0)))])).with_text("{U}{U}: Target creature you control gains flying until end of turn. Sacrifice it at the beginning of the next end step."))
}
