use crate::ids::SEIZE_THE_DAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Seize the Day: Untap target creature. After this main phase, there is an additional combat phase followed by an additional main phase.
// Flashback {2}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEIZE_THE_DAY, "Seize the Day", "{3}{R}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::additional_combat_and_main_phase(),
            ]),
        )
        .with_ability(Ability::flashback("{2}{R}"))
}
