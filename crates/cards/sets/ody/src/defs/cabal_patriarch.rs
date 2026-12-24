use crate::helpers::*;
use crate::ids::CABAL_PATRIARCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cabal Patriarch: {2}{B}, Sacrifice a creature: Target creature gets -2/-2 until end of turn.
// {2}{B}, Exile a creature card from your graveyard: Target creature gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CABAL_PATRIARCH, "Cabal Patriarch", "{3}{B}{B}{B}", &["Human", "Wizard"], 5, 5)
    .legendary()
    .with_ability(Ability::activated(vec![mana("{2}{B}"), Cost::SacrificeMatching(ObjectFilter::creature())], vec![TargetSpec::creature()], Effect::pump(0, -2, -2)).with_text("{2}{B}, Sacrifice a creature: Target creature gets -2/-2 until end of turn."))
    .with_ability(Ability::activated(vec![mana("{2}{B}"), Cost::exile_cards(creature_card_in_your_graveyard(), 1)], vec![TargetSpec::creature()], Effect::pump(0, -2, -2)).with_text("{2}{B}, Exile a creature card from your graveyard: Target creature gets -2/-2 until end of turn."))
}
