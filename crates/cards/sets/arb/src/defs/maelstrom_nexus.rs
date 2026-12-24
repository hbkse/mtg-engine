use crate::ids::MAELSTROM_NEXUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Maelstrom Nexus: The first spell you cast each turn has cascade. (When you cast your first spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MAELSTROM_NEXUS, "Maelstrom Nexus", "{W}{U}{B}{R}{G}").with_ability(
        Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell().nth_spell_this_turn(1),
            ability: Box::new(Ability::cascade()),
        }),
    )
}
