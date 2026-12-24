use crate::ids::ALLEY_ASSAILANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Alley Assailant: This creature enters tapped.
// Disguise {4}{B}{B} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// When this creature is turned face up, target opponent loses 3 life and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALLEY_ASSAILANT, "Alley Assailant", "{2}{B}", &["Vampire", "Rogue"], 3, 3)
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::disguise("{4}{B}{B}"))
        .with_ability(
            Ability::triggered(
                Trigger::turned_face_up(),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::LoseLife {
                        player: PlayerRef::Target(0),
                        amount: Amount::Fixed(3),
                    },
                    Effect::gain_life(3),
                ]),
            )
            .with_text("When this creature is turned face up, target opponent loses 3 life and you gain 3 life."),
        )
}
