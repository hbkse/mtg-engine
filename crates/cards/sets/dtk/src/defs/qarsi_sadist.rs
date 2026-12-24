use crate::helpers::*;
use crate::ids::QARSI_SADIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Qarsi Sadist: Exploit (When this creature enters, you may sacrifice a creature.)
// When this creature exploits a creature, target opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(QARSI_SADIST, "Qarsi Sadist", "{1}{B}", &["Human", "Cleric"], 1, 3)
    .with_ability(Ability::exploit())
    .with_ability(
        Ability::triggered(
            Trigger::exploits(ObjectFilter::creature()),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                lose(2, PlayerRef::Target(0)),
                Effect::gain_life(2),
            ]),
        )
        .with_text("When this creature exploits a creature, target opponent loses 2 life and you gain 2 life."),
    )
}
