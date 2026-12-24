use crate::ids::RESIZE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Resize: Target creature gets +3/+3 until end of turn.
// Recover {1}{G} (When a creature is put into your graveyard from the battlefield, you may pay {1}{G}. If you do, return this card from your graveyard to your hand. Otherwise, exile this card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(RESIZE, "Resize", "{1}{G}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 3, 3))
        .with_ability(Ability::recover("{1}{G}"))
}
