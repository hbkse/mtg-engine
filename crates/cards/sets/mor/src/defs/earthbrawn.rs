use crate::ids::EARTHBRAWN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Earthbrawn: Target creature gets +3/+3 until end of turn.
// Reinforce 1—{1}{G} ({1}{G}, Discard this card: Put a +1/+1 counter on target creature.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(EARTHBRAWN, "Earthbrawn", "{1}{G}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 3, 3))
        .with_ability(Ability::reinforce(Amount::Fixed(1), "{1}{G}"))
}
