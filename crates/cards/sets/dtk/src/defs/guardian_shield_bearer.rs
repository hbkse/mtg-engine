use crate::helpers::*;
use crate::ids::GUARDIAN_SHIELD_BEARER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Guardian Shield-Bearer: Megamorph {3}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
// When this creature is turned face up, put a +1/+1 counter on another target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GUARDIAN_SHIELD_BEARER, "Guardian Shield-Bearer", "{1}{G}", &["Human", "Soldier"], 2, 1)
    .with_ability(Ability::megamorph("{3}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::object(creatures_you_control().other())],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("When this creature is turned face up, put a +1/+1 counter on another target creature you control."),
    )
}
