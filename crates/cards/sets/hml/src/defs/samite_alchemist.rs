use crate::helpers::*;
use crate::ids::SAMITE_ALCHEMIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Samite Alchemist: {W}{W}, {T}: Prevent the next 4 damage that would be dealt this turn to target creature you control. Tap that creature. It doesn't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAMITE_ALCHEMIST,"Samite Alchemist","{3}{W}",&["Human","Cleric"],0,2)
.with_ability(Ability::activated(vec![mana("{W}{W}"), Cost::Tap], vec![TargetSpec::creature().you_control()], Effect::seq(vec![Effect::prevent_next_damage_to_target(0, Amount::Fixed(4)), Effect::Tap(Objects::Target(0)), Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), Some(PlayerRef::Controller))])).with_text("{W}{W}, {T}: Prevent the next 4 damage that would be dealt this turn to target creature you control. Tap that creature. It doesn't untap during your next untap step."))
}
