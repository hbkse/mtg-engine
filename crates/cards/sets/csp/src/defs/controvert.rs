use crate::ids::CONTROVERT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Controvert: Counter target spell.
// Recover {2}{U}{U} (When a creature is put into your graveyard from the battlefield, you may pay {2}{U}{U}. If you do, return this card from your graveyard to your hand. Otherwise, exile this card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONTROVERT, "Controvert", "{2}{U}{U}")
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
        .with_ability(Ability::recover("{2}{U}{U}"))
}
