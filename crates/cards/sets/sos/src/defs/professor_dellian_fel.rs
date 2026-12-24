use crate::ids::PROFESSOR_DELLIAN_FEL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Professor Dellian Fel: +2: You gain 3 life.
// 0: You draw a card and lose 1 life.
// −3: Destroy target creature.
// −6: You get an emblem with "Whenever you gain life, target opponent loses that much life."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(PROFESSOR_DELLIAN_FEL, "Professor Dellian Fel", "{2}{B}{G}", "Dellian", 5)
        .legendary()
        .with_ability(Ability::loyalty(2, vec![], Effect::gain_life(3)).with_text("+2: You gain 3 life."))
        .with_ability(
            Ability::loyalty(
                0,
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Fixed(1),
                    },
                ]),
            )
            .with_text("0: You draw a card and lose 1 life."),
        )
        .with_ability(
            Ability::loyalty(-3, vec![TargetSpec::creature()], Effect::Destroy(Objects::Target(0)))
                .with_text("−3: Destroy target creature."),
        )
        .with_ability(
            Ability::loyalty(
                -6,
                vec![],
                Effect::CreateEmblem {
                    player: mtg_engine_core::effect::PlayerRef::Controller,
                    abilities: vec![Ability::triggered(
                        Trigger::gains_life(Who::You, false),
                        vec![TargetSpec::opponent()],
                        Effect::LoseLife {
                            player: PlayerRef::Target(0),
                            amount: Amount::EventAmount,
                        },
                    )
                    .with_text("Whenever you gain life, target opponent loses that much life.")],
                },
            )
            .with_text("−6: You get an emblem with \"Whenever you gain life, target opponent loses that much life.\""),
        )
}
