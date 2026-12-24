use crate::ids::GRIP_OF_THE_ROIL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Grip of the Roil: Surge {1}{U} (You may cast this spell for its surge cost if you or a teammate has cast another spell this turn.)
// Tap target creature. It doesn't untap during its controller's next untap step.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRIP_OF_THE_ROIL, "Grip of the Roil", "{2}{U}")
        .with_ability(Ability::surge("{1}{U}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
                Effect::draw(1),
            ]),
        )
}
