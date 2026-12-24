use crate::ids::DIZZY_SPELL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dizzy Spell: Target creature gets -3/-0 until end of turn.
// Transmute {1}{U}{U} ({1}{U}{U}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIZZY_SPELL, "Dizzy Spell", "{U}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -3, 0))
        .with_ability(Ability::transmute("{1}{U}{U}"))
}
