use crate::helpers::*;
use crate::ids::GLASSBLOWERS_PUZZLEKNOT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Glassblower's Puzzleknot: When this artifact enters, scry 2, then you get {E}{E}. (You get two energy counters. To scry 2, look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
// {2}{U}, Sacrifice this artifact: Scry 2, then you get {E}{E}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GLASSBLOWERS_PUZZLEKNOT, "Glassblower's Puzzleknot", "{2}")
        .with_ability(Ability::when_enters(Effect::seq(vec![Effect::scry(2), Effect::energy(PlayerRef::Controller, 2)])).with_text("When this artifact enters, scry 2, then you get {E}{E}. (You get two energy counters. To scry 2, look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)"))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{U}"), Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![Effect::scry(2), Effect::energy(PlayerRef::Controller, 2)]),
            )
            .with_text("{2}{U}, Sacrifice this artifact: Scry 2, then you get {E}{E}."),
        )
}
