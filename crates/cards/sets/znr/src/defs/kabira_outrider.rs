use crate::helpers::*;
use crate::ids::KABIRA_OUTRIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kabira Outrider: When this creature enters, target creature gets +1/+1 until end of turn for each creature in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(KABIRA_OUTRIDER, "Kabira Outrider", "{3}{W}", &["Human", "Warrior"], 3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::Pump {
                    what: Objects::Target(0),
                    power: party_size(),
                    toughness: party_size(),
                },
            )
            .with_text("When this creature enters, target creature gets +1/+1 until end of turn for each creature in your party."),
        )
}
