use crate::helpers::*;
use crate::ids::HUNTING_TRIAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Hunting Triad: Create three 1/1 green Elf Warrior creature tokens.
// Reinforce 3—{3}{G} ({3}{G}, Discard this card: Put three +1/+1 counters on target creature.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HUNTING_TRIAD, "Hunting Triad", "{3}{G}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Elf"])
        .spell(
            vec![],
            Effect::create_tokens(token("lrw", crate::token_ids::ELF_WARRIOR_1_1_GREEN), 3),
        )
        .with_ability(Ability::reinforce(Amount::Fixed(3), "{3}{G}"))
}
