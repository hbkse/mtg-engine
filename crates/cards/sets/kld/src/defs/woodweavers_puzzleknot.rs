use crate::helpers::*;
use crate::ids::WOODWEAVERS_PUZZLEKNOT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Woodweaver's Puzzleknot: When this artifact enters, you gain 3 life and get {E}{E}{E} (three energy counters).
// {2}{G}, Sacrifice this artifact: You gain 3 life and get {E}{E}{E}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WOODWEAVERS_PUZZLEKNOT, "Woodweaver's Puzzleknot", "{2}")
        .with_ability(Ability::when_enters(Effect::seq(vec![Effect::gain_life(3), Effect::energy(PlayerRef::Controller, 3)])).with_text("When this artifact enters, you gain 3 life and get {E}{E}{E} (three energy counters)."))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{G}"), Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![Effect::gain_life(3), Effect::energy(PlayerRef::Controller, 3)]),
            )
            .with_text("{2}{G}, Sacrifice this artifact: You gain 3 life and get {E}{E}{E}."),
        )
}
