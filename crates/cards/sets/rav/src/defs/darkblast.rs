use crate::ids::DARKBLAST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Darkblast: Target creature gets -1/-1 until end of turn.
// Dredge 3 (If you would draw a card, you may mill three cards instead. If you do, return this card from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DARKBLAST, "Darkblast", "{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -1, -1))
        .with_ability(Ability::dredge(3))
}
