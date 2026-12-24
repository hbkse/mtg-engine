use crate::helpers::*;
use crate::ids::CLOUDHOOF_KIRIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Cloudhoof Kirin: Flying
// Whenever you cast a Spirit or Arcane spell, you may have target player mill X cards, where X is that spell's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLOUDHOOF_KIRIN, "Cloudhoof Kirin", "{3}{U}{U}", &["Kirin", "Spirit"], 4, 4)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![TargetSpec::player()], Effect::Optional { effect: Box::new(Effect::Mill { player: PlayerRef::Target(0), count: that_spells_mana_value() }) }).with_text("Whenever you cast a Spirit or Arcane spell, you may have target player mill X cards, where X is that spell's mana value."))
}
