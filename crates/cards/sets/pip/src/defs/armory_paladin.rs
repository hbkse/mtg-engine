use crate::helpers::*;
use crate::ids::ARMORY_PALADIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Armory Paladin: Trample
// Whenever you cast an Aura or Equipment spell, exile the top card of your library. You may play that card until the end of your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARMORY_PALADIN, "Armory Paladin", "{1}{R}{W}", &["Human", "Knight"], 3, 3).with_keywords(&[Keyword::Trample]).with_ability(Ability::triggered(Trigger::you_cast(ObjectFilter::spell().subtype("Aura").subtype("Equipment")), vec![], may_play_top(1, None, PlayUntil::EndOfYourNextTurn)).with_text("Whenever you cast an Aura or Equipment spell, exile the top card of your library. You may play that card until the end of your next turn."))
}
