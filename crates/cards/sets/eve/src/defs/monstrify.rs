use crate::ids::MONSTRIFY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Monstrify: Target creature gets +4/+4 until end of turn.
// Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MONSTRIFY, "Monstrify", "{3}{G}")
        .with_ability(Ability::retrace())
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 4, 4))
}
