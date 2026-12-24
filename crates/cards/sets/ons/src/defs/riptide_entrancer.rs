use crate::helpers::*;
use crate::ids::RIPTIDE_ENTRANCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Riptide Entrancer: Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, gain control of target creature that player controls. (This effect lasts indefinitely.)
// Morph {U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIPTIDE_ENTRANCER,
        "Riptide Entrancer",
        "{1}{U}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![creature_that_player_controls()],
            may_sacrifice_it(Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            }),
        )
        .with_text("Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, gain control of target creature that player controls."),
    )
    .with_ability(Ability::morph("{U}{U}"))
}
