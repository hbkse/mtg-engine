use crate::ids::GLACIAL_GRASP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Glacial Grasp: Tap target creature. Its controller mills two cards. That creature doesn't untap during its controller's next untap step. (They put the top two cards of their library into their graveyard.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GLACIAL_GRASP, "Glacial Grasp", "{2}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Tap(Objects::Target(0)),
            Effect::Mill {
                player: PlayerRef::ControllerOfTarget(0),
                count: Amount::Fixed(2),
            },
            Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
            Effect::draw(1),
        ]),
    )
}
