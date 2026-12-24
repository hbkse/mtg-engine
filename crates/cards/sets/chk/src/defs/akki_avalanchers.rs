use crate::ids::AKKI_AVALANCHERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Akki Avalanchers: Sacrifice a land: This creature gets +2/+0 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AKKI_AVALANCHERS, "Akki Avalanchers", "{R}", &["Goblin", "Warrior"], 1, 1)
.with_ability(Ability::activated(vec![Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Land).you_control())], vec![], Effect::pump_self(2, 0)).activate_only_once_each_turn().with_text("Sacrifice a land: This creature gets +2/+0 until end of turn. Activate only once each turn."))
}
