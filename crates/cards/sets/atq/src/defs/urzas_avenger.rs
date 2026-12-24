use crate::helpers::*;
use crate::ids::URZAS_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Urza's Avenger: {0}: This creature gets -1/-1 and gains your choice of banding, flying, first strike, or trample until end of turn. (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(URZAS_AVENGER, "Urza's Avenger", "{6}", &["Shapeshifter"], 4, 4).also_type(CardType::Artifact)// Rule 608.2d: which ability is chosen as it resolves.
.with_ability(Ability::activated(vec![mana("{0}")], vec![], Effect::seq(vec![Effect::pump_self(-1, -1), Effect::ChoiceOf(vec![Effect::gain_keyword(Objects::This, Keyword::Banding), Effect::gain_keyword(Objects::This, Keyword::Flying), Effect::gain_keyword(Objects::This, Keyword::FirstStrike), Effect::gain_keyword(Objects::This, Keyword::Trample)])])).with_text("{0}: This creature gets -1/-1 and gains your choice of banding, flying, first strike, or trample until end of turn."))
}
