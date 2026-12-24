use crate::ids::RAL_ZAREK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ral Zarek: +1: Tap target permanent, then untap another target permanent.
// −2: Ral Zarek deals 3 damage to any target.
// −7: Flip five coins. Take an extra turn after this one for each coin that comes up heads.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(RAL_ZAREK, "Ral Zarek", "{2}{U}{R}", "Ral", 4)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![
                    TargetSpec::object(ObjectFilter::permanent()),
                    TargetSpec::object(ObjectFilter::permanent()).different_from_target(0),
                ],
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(1)),
                ]),
            )
            .with_text("+1: Tap target permanent, then untap another target permanent."),
        )
        .with_ability(
            Ability::loyalty(-2, vec![TargetSpec::any_target()], Effect::damage(3, 0))
                .with_text("−2: Ral Zarek deals 3 damage to any target."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![],
                Effect::seq(vec![
                    Effect::flip_coins(5).named("wins"),
                    Effect::Repeat {
                        times: Amount::named("wins"),
                        effect: Box::new(Effect::ExtraTurn {
                            player: PlayerRef::Controller,
                            rules: vec![],
                        }),
                    },
                ]),
            )
            .with_text("−7: Flip five coins. Take an extra turn after this one for each coin that comes up heads."),
        )
}
