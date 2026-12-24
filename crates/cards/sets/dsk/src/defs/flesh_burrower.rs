use crate::ids::FLESH_BURROWER;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Flesh Burrower: Deathtouch
// Whenever this creature attacks, another target creature you control gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLESH_BURROWER, "Flesh Burrower", "{1}{G}", &["Insect"], 2, 2)
        .with_keywords(&[Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::creature().you_control().other()],
                Effect::gain_keyword(Objects::Target(0), Deathtouch),
            )
            .with_text("Whenever this creature attacks, another target creature you control gains deathtouch until end of turn."),
        )
}
