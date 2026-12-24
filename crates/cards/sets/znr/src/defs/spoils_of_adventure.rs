use crate::helpers::*;
use crate::ids::SPOILS_OF_ADVENTURE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Spoils of Adventure: This spell costs {1} less to cast for each creature in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
// You gain 3 life and draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPOILS_OF_ADVENTURE, "Spoils of Adventure", "{4}{W}{U}")
        .with_ability(Ability::CostsLessBy(party_size()))
        .spell(
            vec![],
            Effect::seq(vec![Effect::gain_life(3), Effect::draw(3)]),
        )
}
