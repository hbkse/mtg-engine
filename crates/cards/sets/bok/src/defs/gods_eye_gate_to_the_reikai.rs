use crate::helpers::*;
use crate::ids::GODS_EYE_GATE_TO_THE_REIKAI;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Colorless;

// Gods' Eye, Gate to the Reikai: {T}: Add {C}.
// When Gods' Eye is put into a graveyard from the battlefield, create a 1/1 colorless Spirit creature token.
pub fn card() -> CardDefinition {
    CardDefinition::land(GODS_EYE_GATE_TO_THE_REIKAI, "Gods' Eye, Gate to the Reikai")
.legendary()
.with_ability(Ability::tap_for_mana(Colorless))
.with_ability(Ability::triggered(Trigger::this_dies(), vec![], Effect::create_tokens(
            token("bok", token_ids::SPIRIT_1_1_COLORLESS),
            1,
        )).with_text("When Gods' Eye is put into a graveyard from the battlefield, create a 1/1 colorless Spirit creature token."))
}
