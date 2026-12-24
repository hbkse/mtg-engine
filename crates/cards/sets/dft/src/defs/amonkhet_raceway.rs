use crate::ids::AMONKHET_RACEWAY;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::TargetSpec;

// Amonkhet Raceway: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// {T}: Add {C}.
// Max speed — {T}: Target creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(AMONKHET_RACEWAY, "Amonkhet Raceway")
        .with_ability(Ability::start_your_engines())
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(Ability::max_speed(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            )
            .with_text("Max speed — {T}: Target creature gains haste until end of turn."),
        ))
}
