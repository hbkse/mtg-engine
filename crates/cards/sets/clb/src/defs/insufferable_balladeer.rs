use crate::helpers::*;
use crate::ids::INSUFFERABLE_BALLADEER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Insufferable Balladeer: Vicious Mockery — When this creature enters, target creature an opponent controls can't block this turn. Goad it. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(INSUFFERABLE_BALLADEER, "Insufferable Balladeer", "{1}{R}", &["Dwarf", "Bard"], 2, 1)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::seq(vec![
                Effect::restrict(Objects::Target(0), Restriction::CantBlock),
                Effect::goad(Objects::Target(0)),
            ]),
        )
        .with_text("Vicious Mockery — When this creature enters, target creature an opponent controls can't block this turn. Goad it."),
    )
}
