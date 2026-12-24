use crate::helpers::*;
use crate::ids::CHALICE_OF_LIFE_CHALICE_OF_DEATH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Chalice of Life: {T}: You gain 1 life. Then if you have at least 10 life more than your starting life total, transform this artifact.
// // Chalice of Death: {T}: Target player loses 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHALICE_OF_LIFE_CHALICE_OF_DEATH, "Chalice of Life", "{3}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::gain_life(1),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Minus(
                                Box::new(Amount::LifeOf(PlayerRef::Controller)),
                                Box::new(Amount::StartingLife),
                            ),
                            n: 10,
                        },
                        Effect::Transform(Objects::This),
                    ),
                ]),
            )
            .with_text("{T}: You gain 1 life. Then if you have at least 10 life more than your starting life total, transform this artifact."),
        )
        .with_back_face(
            CardDefinition::artifact(CHALICE_OF_LIFE_CHALICE_OF_DEATH, "Chalice of Death", "").with_ability(
                Ability::activated(
                    vec![Cost::Tap],
                    vec![TargetSpec::player()],
                    lose(5, PlayerRef::Target(0)),
                )
                .with_text("{T}: Target player loses 5 life."),
            ),
        )
}
