use crate::ids::SLEEP_OF_THE_DEAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Sleep of the Dead: Tap target creature. It doesn't untap during its controller's next untap step.
// Escape—{2}{U}, Exile three other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SLEEP_OF_THE_DEAD, "Sleep of the Dead", "{U}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                // Rules 502.3 / 611.2a: through its controller's next untap step.
                Effect::doesnt_untap_during_next_untap_step(
                    Objects::Target(0),
                    Some(PlayerRef::ControllerOfTarget(0)),
                ),
            ]),
        )
        .with_ability(Ability::escape("{2}{U}", 3))
}
