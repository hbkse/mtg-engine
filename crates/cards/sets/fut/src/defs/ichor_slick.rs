use crate::ids::ICHOR_SLICK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Ichor Slick: Target creature gets -3/-3 until end of turn.
// Cycling {2} ({2}, Discard this card: Draw a card.)
// Madness {3}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ICHOR_SLICK, "Ichor Slick", "{2}{B}")
        .with_ability(Ability::cycling("{2}"))
        .with_ability(Ability::madness("{3}{B}"))
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -3, -3))
}
