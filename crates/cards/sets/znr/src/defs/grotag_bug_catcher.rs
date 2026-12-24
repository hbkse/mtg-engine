use crate::helpers::*;
use crate::ids::GROTAG_BUG_CATCHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Grotag Bug-Catcher: Trample
// Whenever this creature attacks, it gets +1/+0 until end of turn for each creature in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GROTAG_BUG_CATCHER, "Grotag Bug-Catcher", "{1}{R}", &["Goblin", "Warrior"], 1, 2)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached_self()),
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: party_size(),
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("Whenever this creature attacks, it gets +1/+0 until end of turn for each creature in your party."),
        )
}
