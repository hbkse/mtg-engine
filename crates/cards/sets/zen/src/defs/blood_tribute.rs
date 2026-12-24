use crate::ids::BLOOD_TRIBUTE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blood Tribute: Kicker—Tap an untapped Vampire you control. (You may tap a Vampire you control in addition to any other costs as you cast this spell.)
// Target opponent loses half their life, rounded up. If this spell was kicked, you gain life equal to the life lost this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLOOD_TRIBUTE, "Blood Tribute", "{4}{B}{B}")
        .with_ability(Ability::kicker_with(vec![Cost::tap_matching(
            ObjectFilter::permanent()
                .subtype("Vampire")
                .you_control()
                .tapped(false),
            1,
        )]))
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Half {
                        of: Box::new(Amount::LifeOf(PlayerRef::Target(0))),
                        round_up: true,
                    },
                }
                .named("life"),
                Effect::when(
                    Condition::Kicked,
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::named("life"),
                    },
                ),
            ]),
        )
}
